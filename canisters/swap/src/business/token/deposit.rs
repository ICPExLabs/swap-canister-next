use std::time::Duration;

use ic_cdk::call::CallErrorExt;
use icrc_ledger_types::{icrc1::transfer::TransferError, icrc2::transfer_from::TransferFromError};

use crate::services::icrc2::{Service, TransferArg, TransferFromArgs};

#[allow(unused)]
use crate::stable::*;
#[allow(unused)]
use crate::types::*;

// ========================== deposit ==========================

// deposit
impl CheckArgs for TokenDepositArgs {
    type Result = (TimestampNanos, SelfCanister, Caller, Nat);
    fn check_args(&self) -> Result<Self::Result, BusinessError> {
        // ! refuse all action about frozen token
        with_state(|s| s.business_token_alive(&self.token))?;

        let token = super::ledger_token(self.token)?;

        // check owner
        let (self_canister, caller) = check_caller(&self.from.owner)?;

        // check to
        assert!(
            self.to.owner != self_canister.id(),
            "to account can not be swap canister"
        );

        super::check_ledger_fee(&token, self.fee.as_ref())?;

        // check meta
        let now = check_meta(&self.memo, &self.created)?;

        Ok((now, self_canister, caller, token.fee))
    }
}

// check forbidden
#[ic_cdk::update(guard = "has_business_token_deposit")]
async fn token_deposit(args: TokenDepositArgs, retries: Option<u8>) -> TokenChangedResult {
    inner_token_deposit(args, retries, true).await.into()
}
#[inline]
pub async fn inner_token_deposit(
    args: TokenDepositArgs,
    retries: Option<u8>,
    push: bool,
) -> Result<candid::Nat, BusinessError> {
    let (now, self_canister, caller, fee) = args.check_args()?;
    // Preserve input validation, but never let the caller set the recovery policy.
    super::super::check_retries(retries.unwrap_or_default());

    let id = with_mut_state(|s| s.pending_deposits_mut().next_id());
    let transfer = TransferFromArgs {
        from: args.from,
        spender_subaccount: None,
        to: Account {
            owner: self_canister.id(),
            subaccount: None,
        },
        amount: args.deposit_amount_without_fee.clone(),
        fee: Some(fee.clone()),
        memo: Some(format!("deposit:{id}").into_bytes().into()),
        created_at_time: Some(now.into_inner()),
    };
    let attempt = TransferAttempt(PendingDeposit {
        id,
        deposit: ArgWithMeta {
            now,
            caller,
            arg: DepositToken {
                token: args.token,
                from: args.from,
                amount: args.deposit_amount_without_fee,
                to: args.to,
            },
            memo: args.memo,
            created: args.created,
        },
        fee,
        status: DepositStatus::CheckTransfer,
    });

    // No swap locks are held across the ledger call. Never replay this call to retry a credit.
    let height = match Service(args.token).icrc_2_transfer_from(transfer).await {
        Ok(Ok(height)) => height,
        Err(err) if err.is_clean_reject() => return Err(err.into()),
        Ok(Err(TransferFromError::Duplicate { .. })) | Err(_) => {
            save(attempt.0.clone());
            return Err(BusinessError::system_error(format!(
                "Deposit {id}: ledger outcome unknown, do not deposit again"
            )));
        }
        Ok(Err(err)) => return Err(err.into()),
    };

    if let Err(err) = credit(&attempt.0, &height) {
        ic_cdk::println!("Deposit {id} awaiting credit: {err}");
        schedule_credit(attempt.0.clone(), height.clone(), 0);
        return Err(BusinessError::system_error(format!(
            "Deposit {id}: received at ledger block {height}, credit pending, do not deposit again"
        )));
    }
    if push {
        crate::business::config::push::inner_push_blocks(true, false);
    }
    Ok(height)
}

// A trap in the ledger callback rolls back to the await, including the returned block
// height. Keep the pre-call arguments for reconciliation, never assume payment succeeded.
struct TransferAttempt(PendingDeposit);

impl Drop for TransferAttempt {
    fn drop(&mut self) {
        if ic_cdk::futures::is_recovering_from_trap() {
            save(self.0.clone());
        }
    }
}

fn save(record: PendingDeposit) {
    with_mut_state(|s| s.pending_deposits_mut().records.insert(record.id, record));
}

fn credit(record: &PendingDeposit, height: &Nat) -> Result<(), BusinessError> {
    let mut deposit = record.deposit.clone();
    // Configuration can change while the ledger is processing the transfer.
    with_state(|s| {
        s.pause_must_be_running().map_err(BusinessError::system_error)?;
        s.business_token_alive(&deposit.arg.token)
    })?;
    super::ledger_token(deposit.arg.token)?;
    let account = TokenAccount::new(deposit.arg.token, deposit.arg.to);
    let locks = match super::super::lock_token_block_chain_and_token_balances(vec![], vec![account], 0)? {
        LockResult::Locked(locks) => locks,
        LockResult::Retry(_) => return Err(BusinessError::TokenBlockChainLocked),
    };
    // A delayed credit must use the current block timestamp and the original caller and metadata.
    deposit.now = TimestampNanos::now();
    with_mut_state(|s| s.business_token_deposit(&locks, deposit, height.clone()))?;
    Ok(())
}

const RETRY_DELAYS: [u64; 5] = [1, 2, 4, 8, 16];

fn schedule_credit(mut record: PendingDeposit, height: Nat, retries: u8) {
    let delay = RETRY_DELAYS.get(retries as usize).copied().unwrap_or(60);
    let retry_at = ic_cdk::api::time() + delay * 1_000_000_000;
    let id = record.id;
    record.status = DepositStatus::PendingCredit {
        height,
        retries,
        retry_at,
    };
    save(record);
    schedule_timer(id, retry_at);
}

fn schedule_timer(id: u64, retry_at: u64) {
    let delay = Duration::from_nanos(retry_at.saturating_sub(ic_cdk::api::time()));
    ic_cdk_timers::set_timer(delay, move || retry_credit(id, retry_at));
}

fn retry_credit(id: u64, scheduled_at: u64) {
    let Some(record) = with_state(|s| s.pending_deposits().records.get(&id)) else {
        return;
    };
    let DepositStatus::PendingCredit {
        ref height,
        retries,
        retry_at,
    } = record.status
    else {
        return;
    };
    if scheduled_at != retry_at {
        return;
    }
    match credit(&record, height) {
        Ok(()) => {
            // No await between crediting the balance and removing the only retryable record.
            with_mut_state(|s| s.pending_deposits_mut().records.remove(&id));
            crate::business::config::push::inner_push_blocks(true, false);
        }
        Err(err) => {
            ic_cdk::println!("Deposit {id} credit retry failed: {err}");
            // Pauses, token configuration changes and accounting errors are not lock failures.
            if !matches!(
                err,
                BusinessError::TokenAccountsLocked(_) | BusinessError::TokenBlockChainLocked
            ) {
                ic_cdk_timers::set_timer(Duration::from_secs(60), move || retry_credit(id, scheduled_at));
                return;
            }
            let height = height.clone();
            let retries = retries.saturating_add(1);
            if retries as usize >= RETRY_DELAYS.len() {
                start_refund(record, height);
            } else {
                schedule_credit(record, height, retries);
            }
        }
    }
}

// The deposit fee was paid by the sender separately. The transfer and the refund
// fee together may spend only the amount received, even for a subaccount deposit.
fn refund_args(record: &PendingDeposit, started_at: u64) -> Option<TransferArg> {
    let deposit = &record.deposit.arg;
    if record.fee == Nat::default() || deposit.amount <= record.fee {
        return None;
    }
    Some(TransferArg {
        from_subaccount: None,
        to: deposit.from,
        amount: deposit.amount.clone() - record.fee.clone(),
        fee: Some(record.fee.clone()),
        memo: Some(format!("refund:{}", record.id).into_bytes().into()),
        created_at_time: Some(started_at),
    })
}

fn start_refund(mut record: PendingDeposit, height: Nat) {
    let started_at = ic_cdk::api::time();
    let Some(args) = refund_args(&record, started_at) else {
        // A positive refund cannot be funded. Keep trying to credit the full amount instead.
        schedule_credit(record, height, RETRY_DELAYS.len() as u8);
        return;
    };

    // Exclude all credit retries before scheduling a transfer. A callback trap leaves
    // this record in Refunding for reconciliation, including across canister upgrades.
    record.status = DepositStatus::Refunding {
        height: height.clone(),
        started_at,
    };
    save(record.clone());
    ic_cdk::futures::spawn(async move {
        let id = record.id;
        let result = Service(record.deposit.arg.token).icrc_1_transfer(args).await;
        match result {
            Ok(Ok(block)) => {
                with_mut_state(|s| s.pending_deposits_mut().records.remove(&id));
                ic_cdk::println!("Deposit {id} refunded at ledger block {block}");
            }
            Err(err) if err.is_clean_reject() => {
                schedule_credit(record, height, RETRY_DELAYS.len() as u8);
            }
            Ok(Err(TransferError::Duplicate { .. })) | Err(_) => {
                record.status = DepositStatus::CheckRefund { height, started_at };
                save(record);
            }
            Ok(Err(err)) => {
                ic_cdk::println!("Deposit {id} refund rejected: {err}");
                schedule_credit(record, height, RETRY_DELAYS.len() as u8);
            }
        }
    });
}

#[ic_cdk::query(guard = "has_business_config_maintaining")]
fn token_pending_deposits(after: u64) -> Vec<PendingDeposit> {
    with_state(|s| s.pending_deposits().page(after))
}

// Timers do not survive upgrades. Rebuild them in bounded pages, independently of maintenance.
pub(crate) fn restore_timers(after: u64) {
    let page = token_pending_deposits(after);
    if let Some(last) = page.last() {
        let next = last.id;
        ic_cdk_timers::set_timer(Duration::ZERO, move || restore_timers(next));
    }
    for record in page {
        if let DepositStatus::PendingCredit { retry_at, .. } = record.status {
            schedule_timer(record.id, retry_at);
        }
    }
}
