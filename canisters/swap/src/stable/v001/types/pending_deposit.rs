use std::ops::Bound::{Excluded, Unbounded};

use super::*;

#[derive(Clone, Debug, CandidType, Deserialize)]
pub enum DepositStatus {
    // The transfer outcome must be checked on the ledger before any credit or refund.
    CheckTransfer,
    PendingCredit { height: Nat, retries: u8, retry_at: u64 },
    Refunding { height: Nat, started_at: u64 },
    CheckRefund { height: Nat, started_at: u64 },
}

#[derive(Clone, Debug, CandidType, Deserialize)]
pub struct PendingDeposit {
    pub id: u64,
    pub deposit: ArgWithMeta<DepositToken>,
    pub fee: Nat,
    pub status: DepositStatus,
}

impl Storable for PendingDeposit {
    fn to_bytes(&self) -> Cow<'_, [u8]> {
        Cow::Owned(ic_canister_kit::common::trap(candid::encode_one(self)))
    }

    fn into_bytes(self) -> Vec<u8> {
        self.to_bytes().into_owned()
    }

    fn from_bytes(bytes: Cow<'_, [u8]>) -> Self {
        ic_canister_kit::common::trap(candid::decode_one(&bytes))
    }

    const BOUND: Bound = Bound::Unbounded;
}

fn init_pending_deposits() -> StableBTreeMap<u64, PendingDeposit> {
    stable::init_map_data(MEMORY_ID_PENDING_DEPOSITS)
}

#[derive(Serialize, Deserialize)]
pub struct PendingDeposits {
    // Only the counter is serialized on upgrade. Successful deposits never insert a row.
    last_id: u64,
    #[serde(skip, default = "init_pending_deposits")]
    pub records: StableBTreeMap<u64, PendingDeposit>,
}

impl Default for PendingDeposits {
    fn default() -> Self {
        Self {
            last_id: 0,
            records: init_pending_deposits(),
        }
    }
}

impl PendingDeposits {
    pub fn next_id(&mut self) -> u64 {
        self.last_id = self
            .last_id
            .checked_add(1)
            .unwrap_or_else(|| ic_cdk::trap("Deposit ID exhausted"));
        self.last_id
    }

    pub fn page(&self, after: u64) -> Vec<PendingDeposit> {
        self.records
            .range((Excluded(after), Unbounded))
            .take(32)
            .map(|entry| entry.value())
            .collect()
    }
}
