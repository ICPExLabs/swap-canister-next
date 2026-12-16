use common::types::{Amm, BusinessError, SelfCanister, SwapTokenPair, TokenAccount, TokenPair, TokenPairAmm};
use ic_canister_kit::types::CanisterId;
use icrc_ledger_types::icrc1::account::Account;

use crate::types::{Business, with_state};

use super::check_token_pair_args;

/// Only user-supplied recipients are checked. Intermediate pool accounts are chosen by the router.
pub fn check_to_account(to: &Account, self_canister: &SelfCanister) -> Result<(), BusinessError> {
    if to.owner == self_canister.id() {
        return Err(BusinessError::Swap("INVALID_TO".into()));
    }
    Ok(())
}

// for pool exist checking and lock accounts
pub fn check_pool(
    swap_pair: &SwapTokenPair,
    self_canister: &SelfCanister,
    liquidity: Option<&Account>,
) -> Result<(TokenPairAmm, Vec<CanisterId>, Vec<TokenAccount>), BusinessError> {
    let SwapTokenPair {
        token: (token_a, token_b),
        amm,
    } = swap_pair;
    let pair = TokenPair::new(*token_a, *token_b);
    check_token_pair_args(&pair)?; // check supported token
    let amm: Amm = amm.as_ref().try_into()?; // parse amm
    let pa = TokenPairAmm { pair, amm };
    // check pool exist
    let (required, dummy_tokens) = with_state(|s| {
        s.business_token_pair_pool_get(&pa)
            .map(|maker| (maker.accounts(self_canister), maker.dummy_canisters()))
    })
    .ok_or(pa.not_exist())?;

    let mut required: Vec<TokenAccount> = required
        .into_iter()
        .flat_map(|account| {
            vec![
                TokenAccount::new(pa.pair.get_token0(), account), // self pool account of token0
                TokenAccount::new(pa.pair.get_token1(), account), // self pool account of token1
            ]
        })
        .collect();

    if let Some(liquidity) = liquidity {
        for token in &dummy_tokens {
            required.push(TokenAccount::new(*token, *liquidity)); // liquidity of account would be changed
        }
    }

    Ok((pa, dummy_tokens, required))
}
