#[allow(unused)]
use ic_canister_kit::identity::caller;

#[allow(unused)]
use crate::stable::*;
#[allow(unused)]
use crate::types::*;

mod query;

pub mod deposit;

pub mod withdraw;

mod transfer;

// Deposits and withdrawals always use the configured positive fee.
pub(super) fn check_ledger_fee(token: &TokenInfo, requested: Option<&Nat>) -> Result<(), BusinessError> {
    if token.fee == *::common::utils::math::ZERO {
        return Err(BusinessError::invalid_transfer_fee(
            token.canister_id,
            token.fee.clone(),
        ));
    }
    if requested.is_some_and(|fee| fee != &token.fee) {
        return Err(BusinessError::BadTransferFee {
            expected_fee: token.fee.clone(),
        });
    }
    Ok(())
}

// Internal LP tokens have no external ledger.
pub(super) fn ledger_token(id: CanisterId) -> Result<TokenInfo, BusinessError> {
    with_state(|s| s.business_tokens_query().remove(&id).map(|t| t.into_owned()))
        .ok_or(BusinessError::NotSupportedToken(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_fee_must_be_positive_and_match_the_configured_fee() {
        let mut token = TokenInfo::new("aaaaa-aa", "Test", "TEST", 8, 10, false);
        assert!(check_ledger_fee(&token, None).is_ok());
        assert!(check_ledger_fee(&token, Some(&token.fee)).is_ok());
        for fee in [0u64, 9, 11] {
            assert!(matches!(
                check_ledger_fee(&token, Some(&Nat::from(fee))),
                Err(BusinessError::BadTransferFee { expected_fee }) if expected_fee == token.fee
            ));
        }

        token.fee = Nat::from(0u64);
        for fee in [None, Some(&token.fee), Some(&Nat::from(10u64))] {
            assert!(matches!(
                check_ledger_fee(&token, fee),
                Err(BusinessError::InvalidTransferFee { .. })
            ));
        }
    }
}
