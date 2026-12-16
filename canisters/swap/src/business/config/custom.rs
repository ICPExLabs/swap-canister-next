#[allow(unused)]
use ic_canister_kit::identity::caller;

#[allow(unused)]
use crate::stable::*;
#[allow(unused)]
use crate::types::*;

// ============================== query ==============================

#[ic_cdk::query]
fn config_token_custom_query() -> Vec<TokenInfo> {
    with_state(|s| s.business_config_token_custom_query())
}

// ============================== update ==============================

// The caller selects a supported ledger, never the fee. Internal LP tokens have no ledger.
#[ic_cdk::update(guard = "has_business_config_custom_token")]
async fn config_token_fee_refresh(canister_id: CanisterId) -> Result<Nat, BusinessError> {
    use crate::business::token::ledger_token;

    let admin = caller();
    let before = ledger_token(canister_id)?;
    let fee = crate::services::icrc2::Service(canister_id).icrc_1_fee().await?;
    if fee == Nat::default() {
        return Err(BusinessError::invalid_transfer_fee(canister_id, fee));
    }

    // The token may have been removed or another refresh may have completed during the call.
    let current = ledger_token(canister_id)?;
    if current.fee == fee {
        return Ok(fee);
    }
    if current != before {
        return Err(BusinessError::system_error("Token changed during fee refresh; retry"));
    }
    ic_cdk::println!("Token fee refresh by {admin}: {canister_id} {} -> {fee}", current.fee);
    with_mut_state(|s| s.business_config_token_fee_refresh(current, fee.clone()));
    Ok(fee)
}

#[ic_cdk::update(guard = "has_business_config_custom_token")]
async fn config_token_custom_put(token: TokenInfo) {
    // preset can not modify
    if with_state(|s| s.business_config_token_preset_query().contains_key(&token.canister_id)) {
        ic_cdk::trap("can not put preset token");
    }
    if with_state(|s| s.business_dummy_tokens_query().contains_key(&token.canister_id)) {
        ic_cdk::trap("can not put dummy token");
    }

    // check standard
    let service = crate::services::icrc2::Service(token.canister_id);
    let (name, symbol, decimals, fee, supported) = futures::future::join5(
        service.icrc_1_name(),
        service.icrc_1_symbol(),
        service.icrc_1_decimals(),
        service.icrc_1_fee(),
        service.icrc_1_supported_standards(),
    )
    .await;
    let name = ic_canister_kit::common::trap_debug(name);
    let symbol = ic_canister_kit::common::trap_debug(symbol);
    let decimals = ic_canister_kit::common::trap_debug(decimals);
    let fee = ic_canister_kit::common::trap_debug(fee);
    let supported = ic_canister_kit::common::trap_debug(supported);
    if token.name != name
        || token.symbol != symbol
        || token.decimals != decimals
        || token.fee != fee
        || !supported.iter().any(|s| s.name == "ICRC-2")
    {
        ic_cdk::trap("token standard not match");
    }

    if token.is_lp_token {
        ic_cdk::trap("custom token can not be lp token");
    }

    // ? check controller

    let arg = ArgWithMeta::data(token);
    with_mut_state(|s| s.business_config_token_custom_put(arg))
}

#[ic_cdk::update(guard = "has_business_config_custom_token")]
async fn config_token_custom_remove(canister_id: CanisterId) -> Option<TokenInfo> {
    // preset can not modify
    if with_state(|s| s.business_config_token_preset_query().contains_key(&canister_id)) {
        ic_cdk::trap("can not put preset token");
    }

    // check balance
    let service = crate::services::icrc2::Service(canister_id);
    let balance = ic_canister_kit::common::trap_debug(
        service
            .icrc_1_balance_of(Account {
                owner: self_canister_id(),
                subaccount: None,
            })
            .await,
    );
    if *::common::utils::math::ZERO < balance {
        ic_cdk::trap(format!("still has balance of token: [{}]", canister_id.to_text()));
    }

    let arg = ArgWithMeta::data(canister_id);
    with_mut_state(|s| s.business_config_token_custom_remove(arg))
}
