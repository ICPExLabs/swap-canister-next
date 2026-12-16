//! https://github.com/dfinity/pocketic
use std::str::FromStr;

use candid::{Nat, Principal, encode_one};
use pocket_ic::{CanisterSettings, CreateCanisterParams, CreateCanisterPlacement, PocketIc};

mod archive_swap;
mod archive_token;
mod icrc2;
mod swap;

// 2T cycles
const INIT_CYCLES: u128 = 2_000_000_000_000;

const WASM_MODULE: &[u8] = include_bytes!("../sources/source_opt.wasm.gz");
const ICRC2_WASM_MODULE: &[u8] = include_bytes!("../../../ledger/ic-icrc1-ledger.wasm");
const ARCHIVE_TOKEN_WASM_MODULE: &[u8] = include_bytes!("../../archive-token/sources/source_opt.wasm.gz");
const ARCHIVE_SWAP_WASM_MODULE: &[u8] = include_bytes!("../../archive-swap/sources/source_opt.wasm.gz");

#[ignore]
#[test]
#[rustfmt::skip]
fn test_swap_business_apis() {
    let pic = PocketIc::new();

    let default_identity = Principal::from_text("2ibo7-dia").unwrap();
    let alice_identity = Principal::from_text("uuc56-gyb").unwrap();
    let bob_identity = Principal::from_text("hqgi5-iic").unwrap(); // cspell: disable-line
    let carol_identity = Principal::from_text("jmf34-nyd").unwrap();
    let anonymous_identity = Principal::from_text("2vxsx-fae").unwrap();

    let canister_id = Principal::from_text("piwiu-wiaaa-aaaaj-azzka-cai").unwrap();
    let token_icp_canister_id = Principal::from_text("ryjl3-tyaaa-aaaaa-aaaba-cai").unwrap();
    let token_sns_icx_canister_id = Principal::from_text("lvfsa-2aaaa-aaaaq-aaeyq-cai").unwrap();
    let token_ck_btc_canister_id = Principal::from_text("mxzaz-hqaaa-aaaar-qaada-cai").unwrap();
    let token_ck_eth_canister_id = Principal::from_text("ss2fx-dyaaa-aaaar-qacoq-cai").unwrap();
    let token_ck_usdt_canister_id = Principal::from_text("cngnf-vqaaa-aaaar-qag4q-cai").unwrap();
    let token_sns_chat_canister_id = Principal::from_text("2ouva-viaaa-aaaaq-aaamq-cai").unwrap();
    let archive_token_canister_id = Principal::from_text("ykio2-paaaa-aaaaj-az5ka-cai").unwrap();
    let archive_swap_canister_id = Principal::from_text("hcnys-xiaaa-aaaai-q3w4q-cai").unwrap();

    fn account(owner: Principal) -> Account {
        Account { owner, subaccount: None }
    }
    fn icrc2_account(owner: Principal) -> icrc2::Account {
        icrc2::Account { owner, subaccount: None }
    }
    fn archive_token_account(owner: Principal) -> archive_token::Account {
        archive_token::Account { owner, subaccount: None }
    }
    fn archive_swap_account(owner: Principal) -> archive_swap::Account {
        archive_swap::Account { owner, subaccount: None }
    }
    fn nat(value: u64) -> candid::Nat {
        Nat::from(value)
    }
    fn principal(text: &str) -> Principal {
        Principal::from_text(text).unwrap()
    }

    pic.create_canister_with_id(Some(default_identity), None, canister_id).unwrap();
    pic.add_cycles(canister_id, 20_000_000_000_000);
    pic.install_canister(canister_id, WASM_MODULE.to_vec(), encode_one(Some(InitArgs::V1(InitArgV1 { maintainers: None, schedule: None, current_archiving_token: Some(CurrentArchiving { canister_id: archive_token_canister_id, length: 0, max_length: 100_000_000, block_height_offset: 0 }), current_archiving_swap: Some(CurrentArchiving { canister_id: archive_swap_canister_id, length: 0, max_length: 100_000_000, block_height_offset: 0 }) }))).unwrap(), Some(default_identity));

    let archive_params = |id| CreateCanisterParams {
        cycles: Some(INIT_CYCLES),
        settings: Some(CanisterSettings {
            controllers: Some(vec![default_identity, canister_id]),
            ..CanisterSettings::default()
        }),
        placement: Some(CreateCanisterPlacement::CanisterId(id)),
    };
    pic.create_canister_with_params(Some(default_identity), archive_params(archive_token_canister_id)).unwrap();
    pic.install_canister(archive_token_canister_id, ARCHIVE_TOKEN_WASM_MODULE.to_vec(), encode_one(Some(archive_token::InitArgs::V1(archive_token::InitArgV1{ maintainers: Some(vec![default_identity]), block_offset: None, host_canister_id: Some(canister_id), max_memory_size_bytes: None }))).unwrap(), Some(default_identity));
    #[allow(unused)] let archive_token = archive_token::PocketedCanisterId::new(archive_token_canister_id, &pic);

    pic.create_canister_with_params(Some(default_identity), archive_params(archive_swap_canister_id)).unwrap();
    pic.install_canister(archive_swap_canister_id, ARCHIVE_SWAP_WASM_MODULE.to_vec(), encode_one(Some(archive_swap::InitArgs::V1(archive_swap::InitArgV1{ maintainers: None, block_offset: None, host_canister_id: Some(canister_id), max_memory_size_bytes: None }))).unwrap(), Some(default_identity));
    #[allow(unused)] let archive_swap = archive_swap::PocketedCanisterId::new(archive_swap_canister_id, &pic);

    // ! 0. deploy tokens
    #[allow(unused)] let token_sns_icx = deploy_icrc2(&pic, default_identity, token_sns_icx_canister_id, "snsICX", 8, 100000, vec![(default_identity, 1_000_000_000_000)], alice_identity);
    #[allow(unused)] let token_ck_btc = deploy_icrc2(&pic, default_identity, token_ck_btc_canister_id, "ckBTC", 8, 10, vec![(default_identity, 100_000_000)], alice_identity);
    #[allow(unused)] let token_ck_eth = deploy_icrc2(&pic, default_identity, token_ck_eth_canister_id, "ckETH", 18, 2_000_000_000_000, vec![(default_identity, 10_000_000_000_000_000_000), (alice_identity, 8_000_000_000_000_000_000)], alice_identity);
    #[allow(unused)] let token_ck_usdt = deploy_icrc2(&pic, default_identity, token_ck_usdt_canister_id, "ckUSDT", 6, 10000, vec![(default_identity, 100_000_000_000_000)], alice_identity);
    #[allow(unused)] let token_sns_chat = deploy_icrc2(&pic, default_identity, token_sns_chat_canister_id, "snsCHAT", 8, 100000, vec![(default_identity, 1_000_000_000_000)], alice_identity);

    use swap::*;

    let pocketed_canister_id = PocketedCanisterId::new(canister_id, &pic);
    #[allow(unused)] let default = pocketed_canister_id.sender(default_identity);
    #[allow(unused)] let alice = pocketed_canister_id.sender(alice_identity);
    #[allow(unused)] let bob = pocketed_canister_id.sender(bob_identity);
    #[allow(unused)] let carol = pocketed_canister_id.sender(carol_identity);
    #[allow(unused)] let anonymous = pocketed_canister_id.sender(anonymous_identity);

    default.config_token_block_chain_update(BlockChainArgs::WasmModuleUpdate(serde_bytes::ByteBuf::from(ARCHIVE_TOKEN_WASM_MODULE.to_vec()))).unwrap();
    default.config_swap_block_chain_update(BlockChainArgs::WasmModuleUpdate(serde_bytes::ByteBuf::from(ARCHIVE_SWAP_WASM_MODULE.to_vec()))).unwrap();

    // 🚩 0 query balances
    assert_eq!(token_sns_icx.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(1_000_000_000_000));
    assert_eq!(token_sns_icx.sender(alice_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(0));
    assert_eq!(token_sns_icx.sender(bob_identity).icrc1_balance_of(icrc2_account(bob_identity)).unwrap(), nat(0));
    assert_eq!(token_ck_btc.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(100_000_000));
    assert_eq!(token_ck_btc.sender(alice_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(0));
    assert_eq!(token_ck_btc.sender(bob_identity).icrc1_balance_of(icrc2_account(bob_identity)).unwrap(), nat(0));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(10_000_000_000_000_000_000));
    assert_eq!(token_ck_eth.sender(alice_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(8_000_000_000_000_000_000));
    assert_eq!(token_ck_eth.sender(bob_identity).icrc1_balance_of(icrc2_account(bob_identity)).unwrap(), nat(0));
    assert_eq!(token_ck_usdt.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(100_000_000_000_000));
    assert_eq!(token_ck_usdt.sender(alice_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(0));
    assert_eq!(token_ck_usdt.sender(bob_identity).icrc1_balance_of(icrc2_account(bob_identity)).unwrap(), nat(0));
    assert_eq!(token_sns_chat.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(1_000_000_000_000));
    assert_eq!(token_sns_chat.sender(alice_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(0));
    assert_eq!(token_sns_chat.sender(bob_identity).icrc1_balance_of(icrc2_account(bob_identity)).unwrap(), nat(0));

    assert_eq!(alice.permission_query().unwrap(), ["PauseQuery", "PermissionQuery", "BusinessTokenDeposit", "BusinessTokenWithdraw", "BusinessTokenTransfer", "BusinessTokenPairLiquidityAdd", "BusinessTokenPairLiquidityRemove", "BusinessTokenPairSwap"].iter().map(|p| p.to_string()).collect::<Vec<_>>());
    assert_eq!(default.permission_query().unwrap(), ["PauseQuery", "PauseReplace", "PermissionQuery", "PermissionFind", "PermissionUpdate", "ScheduleFind", "ScheduleReplace", "ScheduleTrigger", "BusinessConfigFeeTo", "BusinessConfigCustomToken", "BusinessConfigMaintaining", "BusinessTokenBalanceBy", "BusinessTokenDeposit", "BusinessTokenWithdraw", "BusinessTokenTransfer", "BusinessTokenPairCreateOrRemove", "BusinessTokenPairLiquidityAdd", "BusinessTokenPairLiquidityRemove", "BusinessTokenPairSwap"].iter().map(|p| p.to_string()).collect::<Vec<_>>());

    // 🚩 0 business config fee to update
    assert_eq!(bob.config_fee_to_query().unwrap_err().reject_message, "Permission 'BusinessConfigFeeTo' is required".to_string());
    assert_eq!(default.config_fee_to_query().unwrap(), FeeTo { token_fee_to: None, swap_fee_to: None });
    assert_eq!(bob.config_fee_to_replace(FeeTo { token_fee_to: Some(account(alice_identity)), swap_fee_to: Some(account(bob_identity)) }).unwrap_err().reject_message, "Permission 'BusinessConfigFeeTo' is required".to_string());
    assert_eq!(default.config_fee_to_replace(FeeTo { token_fee_to: Some(account(alice_identity)), swap_fee_to: Some(account(bob_identity)) }).unwrap(), FeeTo { token_fee_to: None, swap_fee_to: None });
    assert_eq!(default.config_fee_to_query().unwrap(), FeeTo { token_fee_to: Some(account(alice_identity)), swap_fee_to: Some(account(bob_identity)) });
    assert_eq!(default.config_fee_to_replace(FeeTo { token_fee_to: None, swap_fee_to: None }).unwrap(), FeeTo { token_fee_to: Some(account(alice_identity)), swap_fee_to: Some(account(bob_identity)) });
    assert_eq!(default.config_fee_to_query().unwrap(), FeeTo { token_fee_to: None, swap_fee_to: None });

    // 🚩 1 business tokens
    let symbols = alice.tokens_query().unwrap().iter().map(|t| t.symbol.clone()).collect::<Vec<_>>();
    assert_eq!(symbols.contains(&"ICP".to_string()), true);
    assert_eq!(symbols.contains(&"ckUSDT".to_string()), true);
    assert_eq!(alice.token_query(token_icp_canister_id).unwrap().unwrap().name, "Internet Computer".to_string());
    assert_eq!(alice.token_balance_of(token_sns_icx_canister_id, account(default_identity)).unwrap_err().reject_message.contains("You can only query your own balance"), true);
    assert_eq!(default.token_balance_by(token_sns_icx_canister_id, account(alice_identity)).unwrap(), nat(0));
    assert_eq!(default.token_balance_of(token_sns_icx_canister_id, account(default_identity)).unwrap(), nat(0));
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(0))]);

    // 🚩 1.1 business tokens deposit
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_ck_eth_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(5_000_000_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, Some(100)).unwrap_err().reject_message.contains("Too many retries"), true);
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_ck_eth_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(5_000_000_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Err(BusinessError::TransferFromError(TransferFromError::InsufficientAllowance { allowance: nat(0) })));
    assert_eq!(token_ck_eth.sender(default_identity).icrc2_approve(icrc2::ApproveArgs::new(icrc2_account(canister_id), nat(1_000_000_000_000_000_000))).unwrap(), icrc2::Result2::Ok(nat(2)));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(9_999_998_000_000_000_000));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(8_000_000_000_000_000_000));
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_ck_eth_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(5_000_000_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Err(BusinessError::TransferFromError(TransferFromError::InsufficientAllowance { allowance: nat(1_000_000_000_000_000_000) })));
    assert_eq!(token_ck_eth.sender(default_identity).icrc2_approve(icrc2::ApproveArgs::new(icrc2_account(canister_id), nat(10_000_000_000_000_000_000))).unwrap(), icrc2::Result2::Ok(nat(3)));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(9_999_996_000_000_000_000));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(8_000_000_000_000_000_000));
    assert_eq!(alice.request_trace_index_get().unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.request_trace_index_get().unwrap(), (0, 0));
    assert_eq!(default.request_trace_get(0).unwrap(), None); // 👁︎
    assert_eq!(alice.block_token_get(1).unwrap_err().reject_message, "Only Maintainers are allowed to query data".to_string()); // 👁︎
    assert_eq!(default.block_token_get(1).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_token_get(0).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(0).unwrap(), None); // 👁︎
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_ck_eth_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(5_000_000_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(4)));
    pic.tick(); // 🕰︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(0).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_eth_canister_id, from: archive_token_account(default_identity), amount: nat(5_000_000_000_000_000_000), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(default.block_token_get(0).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(0).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:5_000_000_000_000_000_000, height:4`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎

    // 🚩 1.2 business tokens balance of
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(4_999_994_000_000_000_000));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(8_000_002_000_000_000_000));
    assert_eq!(default.token_balance_of(token_ck_eth_canister_id, account(default_identity)).unwrap(), nat(5_000_000_000_000_000_000));
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(5_000_000_000_000_000_000))]);

    // 🚩 1.3 business tokens withdraw
    assert_eq!(default.token_withdraw(TokenWithdrawArgs { token: token_ck_eth_canister_id, from: account(default_identity), withdraw_amount_without_fee: nat(15_000_000_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Err(BusinessError::InsufficientBalance { token: token_ck_eth_canister_id, balance: nat(5_000_000_000_000_000_000) }));
    assert_eq!(default.request_trace_get(1).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(1).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(1).unwrap(), None); // 👁︎
    assert_eq!(default.token_withdraw(TokenWithdrawArgs { token: token_ck_eth_canister_id, from: account(default_identity), withdraw_amount_without_fee: nat(999_998_000_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(5)));
    pic.tick(); // 🕰︎
    assert_token_block_withdraw(archive_token.sender(default_identity).get_block(1).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_eth_canister_id, from: archive_token_account(default_identity), amount: nat(1_000_000_000_000_000_000), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(default.block_token_get(1).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(1).unwrap().unwrap().traces[0].1, format!("*Withdraw* `token:[{}], from:({}.), to:({}.), amount:1_000_000_000_000_000_000, height:5`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(4_000_000_000_000_000_000))]);

    // 🚩 1.4 business tokens balance of
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(5_999_992_000_000_000_000));
    assert_eq!(token_ck_eth.sender(default_identity).icrc1_balance_of(icrc2_account(alice_identity)).unwrap(), nat(8_000_004_000_000_000_000));
    assert_eq!(default.token_balance_of(token_ck_eth_canister_id, account(default_identity)).unwrap(), nat(4_000_000_000_000_000_000));
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(4_000_000_000_000_000_000))]);

    // 🚩 1.5 business tokens transfer
    assert_eq!(alice.token_balance_of(token_ck_eth_canister_id, account(alice_identity)).unwrap(), nat(0));
    assert_eq!(default.token_transfer(TokenTransferArgs { token: token_ck_eth_canister_id, from: account(default_identity), transfer_amount_without_fee: Nat::from_str("1_000_000_000_000_000_000_000").unwrap(), to: account(alice_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Err(BusinessError::InsufficientBalance { token: token_ck_eth_canister_id, balance: nat(4_000_000_000_000_000_000) }));
    assert_eq!(default.request_trace_get(2).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(2).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(2).unwrap(), None); // 👁︎
    assert_eq!(default.token_transfer(TokenTransferArgs { token: token_ck_eth_canister_id, from: account(default_identity), transfer_amount_without_fee: nat(1_000_000_000_000_000_000), to: account(alice_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(1_000_000_000_000_000_000)));
    pic.tick(); // 🕰︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(2).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_canister_id, from: archive_token_account(default_identity), amount: nat(1_000_000_000_000_000_000), to: archive_token_account(alice_identity), fee: None }); // 👁︎
    assert_eq!(default.block_token_get(2).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(2).unwrap().unwrap().traces[0].1, format!("*Transfer* `token:[{}], from:({}.), to:({}.), amount:1_000_000_000_000_000_000, fee:None`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), alice_identity.to_text())); // 👁︎
    assert_eq!(default.token_balance_of(token_ck_eth_canister_id, account(default_identity)).unwrap(), nat(3_000_000_000_000_000_000));
    assert_eq!(alice.token_balance_of(token_ck_eth_canister_id, account(alice_identity)).unwrap(), nat(1_000_000_000_000_000_000));

    // 🚩 2 business pair fee_to
    // assert_eq!(default.config_fee_to_replace(FeeTo { token_fee_to: Some(account(alice_identity)), swap_fee_to: Some(account(bob_identity)) }).unwrap(), FeeTo { token_fee_to: None, swap_fee_to: None });

    // 🚩 2.1 business pairs
    let token_ck_eth_token_ck_usdt_dummy_canister_id = principal("vbofh-iir37-5dl7k-cqehz-wje4h-f2j2s-w4oor-zp54z-7edqh-p3nr7-gb4");
    let token_ck_eth_token_ck_usdt_subaccount = hex::decode("11dffa35fd42810f9b249c39749d4adc73a397f799f90703bf6d8fcc1ef7d92c").unwrap();
    assert_eq!(alice.pairs_query().unwrap(), Vec::new());
    assert_eq!(alice.pair_query(TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap(), None);
    assert_eq!(alice.pair_create(TokenPairCreateOrRemoveArgs { pool: TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }, memo: None, created: None }).unwrap_err().reject_message, "Permission 'BusinessTokenPairCreateOrRemove' is required".to_string());
    assert_eq!(default.tokens_balance_of(account(default_identity)).unwrap().contains(&(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))), false);
    assert_eq!(alice.block_swap_get(1).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(3).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(0).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(0).unwrap(), None); // 👁︎
    assert_eq!(default.pair_create(TokenPairCreateOrRemoveArgs { pool: TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }, memo: None, created: None }).unwrap(), TokenPairCreateOrRemoveResult::Ok(MarketMakerView::SwapV2(SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() })));
    // assert_eq!(default.config_protocol_fee_replace(token_ck_eth_token_ck_usdt_subaccount.clone().into(), Some(SwapRatio { numerator: 1, denominator: 6 })).unwrap(), None);
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(0).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_swap_block_pair_create(archive_swap.sender(default_identity).get_block(0).unwrap().unwrap(), archive_swap::PairCreate { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id  }, amm: archive_swap::Amm::SwapV2T3 }, creator: default_identity  }); // 👁︎
    assert_eq!(default.block_swap_get(0).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(3).unwrap().unwrap().traces[0].1, format!("*TokenPairCreate* `token0:[{}], token1:[{}], amm:swap_v2_0.3%, subaccount:({}), dummyCanisterId:[{}]`", token_ck_eth_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), token_ck_eth_token_ck_usdt_dummy_canister_id.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(4).unwrap(), None); // 👁︎
    assert_eq!(alice.pairs_query().unwrap()[0], (TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }, MarketMakerView::SwapV2(SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() })));
    assert_eq!(alice.pair_query(TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap().unwrap(), MarketMakerView::SwapV2(SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() }));
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(3_000_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(0)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_tokens_balance(alice.tokens_balance_of(Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_ck_eth_canister_id, nat(0)), (token_ck_usdt_canister_id, nat(0)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))]);

    // 🚩 2.2 business pair liquidity add
    assert_eq!(alice.pair_liquidity_add(TokenPairLiquidityAddArgs { liquidity_min: None, swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), amount_desired: (nat(1), nat(1)), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityAddResult::Err(BusinessError::NotOwner(default_identity)));
    assert_eq!(default.pair_liquidity_add(TokenPairLiquidityAddArgs { liquidity_min: None, swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), amount_desired: (nat(2_000_000_000_000_000_000), nat(200_000_000_000)), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityAddResult::Err(BusinessError::InsufficientBalance{ token: token_ck_usdt_canister_id, balance: nat(0) }));
    assert_eq!(token_ck_usdt.sender(default_identity).icrc2_approve(icrc2::ApproveArgs::new(icrc2_account(canister_id), nat(900_000_000_000))).unwrap(), icrc2::Result2::Ok(nat(1)));
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_ck_usdt_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(800_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(2)));
    pic.tick(); // 🕰︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(3).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_usdt_canister_id, from: archive_token_account(default_identity), amount: nat(800_000_000_000), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(default.block_token_get(3).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(4).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:800_000_000_000, height:2`", token_ck_usdt_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap(), None); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(4).unwrap(), None); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(5).unwrap(), None); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(6).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(4).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_token_get(5).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_token_get(6).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(1).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(1).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.pair_liquidity_add(TokenPairLiquidityAddArgs { liquidity_min: None, swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), amount_desired: (nat(2_000_000_000_000_000_000), nat(400_000_000_000)), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityAddResult::Ok(TokenPairLiquidityAddSuccess { liquidity: nat(894_427_190_999_915), amount: (nat(2_000_000_000_000_000_000), nat(400_000_000_000)) }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(1).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(2).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(3).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_swap_block_pair_v2_mint(archive_swap.sender(default_identity).get_block(1).unwrap().unwrap(), archive_swap::SwapV2MintToken { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amount0: nat(2_000_000_000_000_000_000), amount1: nat(400_000_000_000), token: token_ck_eth_token_ck_usdt_dummy_canister_id, amount: nat(894_427_190_999_915) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(2).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, block_timestamp: 0, supply: nat(894_427_190_999_915), reserve0: nat(2_000_000_000_000_000_000), reserve1: nat(400_000_000_000), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(4).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_canister_id, from: archive_token_account(default_identity), amount: nat(2_000_000_000_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(5).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token_account(default_identity), amount: nat(400_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(6).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_eth_token_ck_usdt_dummy_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, amount: nat(894_427_190_999_915), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(7).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(4).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(5).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(6).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(7).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:2_000_000_000_000_000_000, done:2_000_000_000_000_000_000`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap().unwrap().traces[2].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:400_000_000_000, done:400_000_000_000`", token_ck_usdt_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap().unwrap().traces[3].1, format!("*PairLiquidityAdd* `amount_a:2_000_000_000_000_000_000, amount_b:400_000_000_000`{}", "")); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap().unwrap().traces[4].1, format!("*PairLiquidityMint(Deposit)* `token:[{}], from[transferred 2 tokens]:({}.{}), to[minted liquidity]:({}.), amount:894_427_190_999_915`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(5).unwrap().unwrap().traces[5].1, format!("*PairLiquidityMint* `token:[{}], to:({}.), amount:894_427_190_999_915`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(6).unwrap(), None); // 👁︎
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "894_427_190_999_915".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "2_000_000_000_000_000_000".to_string(), reserve1: "400_000_000_000".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "894_427_190_999_915".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "2_000_000_000_000_000_000".to_string(), reserve1: "400_000_000_000".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(1_000_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(400_000_000_000)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(894_427_190_999_915))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_ck_eth_canister_id, nat(2_000_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(400_000_000_000)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))]);

    // 🚩 2.3 business pair swap extra tokens for tokens
    let token_sns_icx_token_ck_usdt_dummy_canister_id = principal("cqghx-dyrhn-uthyh-esofu-7ydwb-butty-mn7ac-4hxww-5d7gh-ubdbs-f7o");
    let token_sns_icx_token_ck_usdt_subaccount = hex::decode("113b6933e0e4938b4fe076086939e18df805c3ded6e8fe63d0230c8bf7f03cf4").unwrap();
    assert_eq!(default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs { from: account(default_identity), amount_in: nat(100_000_000), amount_out_min: nat(100_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Err(BusinessError::TokenPairAmmNotExist(TokenPairAmm { pair: TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: Amm::SwapV2H1 })));
    assert_eq!(default.pair_create(TokenPairCreateOrRemoveArgs { pool: TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_1%".to_string() }, memo: None, created: None }).unwrap(), TokenPairCreateOrRemoveResult::Ok(MarketMakerView::SwapV2(SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() })));
    // assert_eq!(default.config_protocol_fee_replace(token_sns_icx_token_ck_usdt_subaccount.clone().into(), Some(SwapRatio { numerator: 1, denominator: 6 })).unwrap(), None);
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(3).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_swap_block_pair_create(archive_swap.sender(default_identity).get_block(3).unwrap().unwrap(), archive_swap::PairCreate { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id  }, amm: archive_swap::Amm::SwapV2H1 }, creator: default_identity  }); // 👁︎
    assert_eq!(default.block_swap_get(3).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(6).unwrap().unwrap().traces[0].1, format!("*TokenPairCreate* `token0:[{}], token1:[{}], amm:swap_v2_1%, subaccount:({}), dummyCanisterId:[{}]`", token_sns_icx_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), token_sns_icx_token_ck_usdt_dummy_canister_id.to_text())); // 👁︎
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_1%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_eq!(default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs { from: account(default_identity), amount_in: nat(100_000_000), amount_out_min: nat(100_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Err(BusinessError::InsufficientBalance { token: token_sns_icx_canister_id, balance: nat(0) }));
    assert_eq!(token_sns_icx.sender(default_identity).icrc2_approve(icrc2::ApproveArgs::new(icrc2_account(canister_id), nat(100_000_000_000))).unwrap(), icrc2::Result2::Ok(nat(1)));
    assert_eq!(default.token_deposit(TokenDepositArgs { token: token_sns_icx_canister_id, from: account(default_identity), deposit_amount_without_fee: nat(20_000_000_000), to: account(default_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(2)));
    pic.tick(); // 🕰︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(7).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(20_000_000_000), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(default.block_token_get(7).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(7).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:20_000_000_000, height:2`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap(), None); // 👁︎
    assert_eq!(default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs { from: account(default_identity), amount_in: nat(100_000_000), amount_out_min: nat(100_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Err(BusinessError::Swap("INSUFFICIENT_LIQUIDITY".to_string())));
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(20_000_000_000)), (token_ck_usdt_canister_id, nat(4_000_00_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(0)), (token_ck_usdt_canister_id, nat(0)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_eq!(default.pair_liquidity_add(TokenPairLiquidityAddArgs { liquidity_min: None, swap_pair: SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }, from: account(default_identity), to: account(default_identity), amount_desired: (nat(10_000_000_000), nat(200_000_000_000)), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityAddResult::Ok(TokenPairLiquidityAddSuccess { liquidity: nat(44_721_359_549), amount: (nat(10_000_000_000), nat(200_000_000_000)) }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(4).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(5).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(6).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_swap_block_pair_v2_mint(archive_swap.sender(default_identity).get_block(4).unwrap().unwrap(), archive_swap::SwapV2MintToken { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amount0: nat(10_000_000_000), amount1: nat(200_000_000_000), token: token_sns_icx_token_ck_usdt_dummy_canister_id, amount: nat(44_721_359_549) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(5).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, block_timestamp: 0, supply: nat(44_721_359_549), reserve0: nat(10_000_000_000), reserve1: nat(200_000_000_000), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(8).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(10_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(9).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token_account(default_identity), amount: nat(200_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(10).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_token_ck_usdt_dummy_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, amount: nat(44_721_359_549), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(11).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(8).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(9).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(10).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(11).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:10_000_000_000, done:10_000_000_000`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap().unwrap().traces[2].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:200_000_000_000, done:200_000_000_000`", token_ck_usdt_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap().unwrap().traces[3].1, format!("*PairLiquidityAdd* `amount_a:10_000_000_000, amount_b:200_000_000_000`{}", "")); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap().unwrap().traces[4].1, format!("*PairLiquidityMint(Deposit)* `token:[{}], from[transferred 2 tokens]:({}.{}), to[minted liquidity]:({}.), amount:44_721_359_549`", token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(8).unwrap().unwrap().traces[5].1, format!("*PairLiquidityMint* `token:[{}], to:({}.), amount:44_721_359_549`", token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(9).unwrap(), None); // 👁︎
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_000_000_000".to_string(), reserve1: "200_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_1%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_000_000_000".to_string(), reserve1: "200_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(10_000_000_000)), (token_ck_usdt_canister_id, nat(200_000_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(44_721_359_549))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_000_000_000)), (token_ck_usdt_canister_id, nat(200_000_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert!(default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs { from: account(default_identity), amount_in: nat(100_000_000), amount_out_min: nat(100_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap_err().reject_message.contains("INSUFFICIENT_OUTPUT_AMOUNT: 1_960_590_157"));
    assert_eq!(default.request_trace_get(9).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(11).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_swap_get(6).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs { from: account(default_identity), amount_in: nat(100_000_000), amount_out_min: nat(1_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Ok(TokenPairSwapTokensSuccess { amounts: vec![nat(100_000_000), nat(1_960_590_157)] }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(6).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_sns_icx_canister_id, token_b: token_ck_usdt_canister_id, amm: archive_swap::Amm::SwapV2H1, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), amount_a: nat(100_000_000), amount_b: nat(1_960_590_157) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(7).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, block_timestamp: 0, supply: nat(44_721_359_549), reserve0: nat(10_100_000_000), reserve1: nat(198_039_409_843), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(8).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(6).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(7).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(8).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(11).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(100_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(12).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, amount: nat(1_960_590_157), to: archive_token_account(default_identity), fee: None }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(13).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(11).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(12).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(13).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(9).unwrap().unwrap().traces[0].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:100_000_000, done:100_000_000`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(9).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:1_960_590_157, done:1_960_590_157`", token_ck_usdt_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(9).unwrap().unwrap().traces[2].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_1%), from:({}.), to:({}.), pay_amount:100_000_000, got_amount:1_960_590_157`", token_sns_icx_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(10).unwrap(), None); // 👁︎
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(9_900_000_000)), (token_ck_usdt_canister_id, nat(201_960_590_157)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(44_721_359_549))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_100_000_000)), (token_ck_usdt_canister_id, nat(198_039_409_843)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_1%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_100_000_000".to_string(), reserve1: "198_039_409_843".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });

    // 🚩 2.4 business pair swap tokens for extra tokens
    assert!(default.pair_swap_tokens_for_exact_tokens(TokenPairSwapTokensForExactTokensArgs { from: account(default_identity), amount_out: nat(39_409_843), amount_in_max: nat(1_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap_err().reject_message.contains("EXCESSIVE_INPUT_AMOUNT: 2_030_607"));
    assert!(default.pair_swap_tokens_for_exact_tokens(TokenPairSwapTokensForExactTokensArgs { from: account(default_identity), amount_out: nat(39_409_843), amount_in_max: nat(2_030_606), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap_err().reject_message.contains("EXCESSIVE_INPUT_AMOUNT: 2_030_607"));
    assert_eq!(default.request_trace_get(10).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(16).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_swap_get(10).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.pair_swap_tokens_for_exact_tokens(TokenPairSwapTokensForExactTokensArgs { from: account(default_identity), amount_out: nat(39_409_843), amount_in_max: nat(2_030_607), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Ok(TokenPairSwapTokensSuccess { amounts: vec![nat(2_030_607), nat(39_409_843)] }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(8).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_sns_icx_canister_id, token_b: token_ck_usdt_canister_id, amm: archive_swap::Amm::SwapV2H1, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), amount_a: nat(2_030_607), amount_b: nat(39_409_843) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(9).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, block_timestamp: 0, supply: nat(44_721_359_549), reserve0: nat(10_102_030_607), reserve1: nat(198_000_000_000), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(10).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(8).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(9).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(10).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(13).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(2_030_607), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(14).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, amount: nat(39_409_843), to: archive_token_account(default_identity), fee: None }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(15).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(13).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(14).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(15).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(10).unwrap().unwrap().traces[0].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:2_030_607, done:2_030_607`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(10).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:39_409_843, done:39_409_843`", token_ck_usdt_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(10).unwrap().unwrap().traces[2].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_1%), from:({}.), to:({}.), pay_amount:2_030_607, got_amount:39_409_843`", token_sns_icx_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(11).unwrap(), None); // 👁︎
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(9_897_969_393)), (token_ck_usdt_canister_id, nat(202_000_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(44_721_359_549))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_102_030_607)), (token_ck_usdt_canister_id, nat(198_000_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_1%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_102_030_607".to_string(), reserve1: "198_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });

    // 🚩 2.5 business pair swap by loan
    let token_sns_icx_token_ck_eth_dummy_canister_id = principal("ayn3r-qthap-u2k6w-4avsn-wwxu3-mowpf-5c42n-p77ru-jb5bn-6srs4-2vq");
    let token_sns_icx_token_ck_eth_subaccount = hex::decode("6703e9a57adc0564db5af4db1d6797a2e69afffe34487a16fa51973558c00185").unwrap();
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_102_030_607".to_string(), reserve1: "198_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[1].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "894_427_190_999_915".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "2_000_000_000_000_000_000".to_string(), reserve1: "400_000_000_000".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    // ICX -> USDT 10_102_030_607 -> 198_000_000_000
    // USDT -> ETH 400_000_000_000 -> 2_000_000_000_000_000_000
    assert_eq!(default.pair_create(TokenPairCreateOrRemoveArgs { pool: TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id, amm: "swap_v2_0.3%".to_string() }, memo: None, created: None }).unwrap(), TokenPairCreateOrRemoveResult::Ok(MarketMakerView::SwapV2(SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() })));
    // assert_eq!(default.config_protocol_fee_replace(token_sns_icx_token_ck_eth_subaccount.clone().into(), Some(SwapRatio { numerator: 1, denominator: 6 })).unwrap(), None);
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(10).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_swap_block_pair_create(archive_swap.sender(default_identity).get_block(10).unwrap().unwrap(), archive_swap::PairCreate { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id  }, amm: archive_swap::Amm::SwapV2T3 }, creator: default_identity  }); // 👁︎
    assert_eq!(default.block_swap_get(10).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.request_trace_get(11).unwrap().unwrap().traces[0].1, format!("*TokenPairCreate* `token0:[{}], token1:[{}], amm:swap_v2_0.3%, subaccount:({}), dummyCanisterId:[{}]`", token_sns_icx_canister_id.to_text(), token_ck_eth_canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount), token_sns_icx_token_ck_eth_dummy_canister_id.to_text())); // 👁︎
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "0".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "0".to_string(), reserve1: "0".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(9_897_969_393)), (token_ck_eth_canister_id, nat(1_000_000_000_000_000_000)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(0))]);
    assert_eq!(default.pair_liquidity_add(TokenPairLiquidityAddArgs { liquidity_min: None, swap_pair: SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_eth_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), amount_desired: (nat(2_000_000_000), nat(100_000_000_000_000_000)), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityAddResult::Ok(TokenPairLiquidityAddSuccess { liquidity: nat(14_142_135_623_730), amount: (nat(2_000_000_000), nat(100_000_000_000_000_000)) }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_eq!(default.block_swap_get(11).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(12).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(13).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_swap_block_pair_v2_mint(archive_swap.sender(default_identity).get_block(11).unwrap().unwrap(), archive_swap::SwapV2MintToken { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id, amount0: nat(2_000_000_000), amount1: nat(100_000_000_000_000_000), token: token_sns_icx_token_ck_eth_dummy_canister_id, amount: nat(14_142_135_623_730) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(12).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, block_timestamp: 0, supply: nat(14_142_135_623_730), reserve0: nat(2_000_000_000), reserve1: nat(100_000_000_000_000_000), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(15).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(2_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(16).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_canister_id, from: archive_token_account(default_identity), amount: nat(100_000_000_000_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(17).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_token_ck_eth_dummy_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, amount: nat(14_142_135_623_730), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(18).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(15).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(16).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(17).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(18).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(12).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:2_000_000_000, done:2_000_000_000`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(12).unwrap().unwrap().traces[2].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:100_000_000_000_000_000, done:100_000_000_000_000_000`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(12).unwrap().unwrap().traces[3].1, format!("*PairLiquidityAdd* `amount_a:2_000_000_000, amount_b:100_000_000_000_000_000`{}", "")); // 👁︎
    assert_eq!(default.request_trace_get(12).unwrap().unwrap().traces[4].1, format!("*PairLiquidityMint(Deposit)* `token:[{}], from[transferred 2 tokens]:({}.{}), to[minted liquidity]:({}.), amount:14_142_135_623_730`", token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(12).unwrap().unwrap().traces[5].1, format!("*PairLiquidityMint* `token:[{}], to:({}.), amount:14_142_135_623_730`", token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap(), None); // 👁︎
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "14_142_135_623_730".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "2_000_000_000".to_string(), reserve1: "100_000_000_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "14_142_135_623_730".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "2_000_000_000".to_string(), reserve1: "100_000_000_000_000_000".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_sns_icx_canister_id, nat(7_897_969_393)), (token_ck_eth_canister_id, nat(900_000_000_000_000_000)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(14_142_135_623_730))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(2_000_000_000)), (token_ck_eth_canister_id, nat(100_000_000_000_000_000)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(0))]);
    // ETH -> ICX 100_000_000_000_000_000 -> 20_000_000_000
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(),                                                                               vec![(token_sns_icx_canister_id, nat( 7_897_969_393)), (token_ck_eth_canister_id, nat(  900_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(202_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_102_030_607)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(198_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat(             0)), (token_ck_eth_canister_id, nat(2_000_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(400_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat( 2_000_000_000)), (token_ck_eth_canister_id, nat(  100_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(              0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(),                                                                               vec![(token_sns_icx_canister_id, nat(             0)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(              0))]);
    assert!(default.pair_swap_by_loan(TokenPairSwapByLoanArgs { from: account(default_identity), loan: nat(2_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }, SwapTokenPair { token: (token_ck_usdt_canister_id, token_ck_eth_canister_id), amm: "swap_v2_0.3%".to_string() }, SwapTokenPair { token: (token_ck_eth_canister_id, token_sns_icx_canister_id), amm: "swap_v2_0.3%".to_string() }, ], to: account(bob_identity), deadline: None, created: None, memo: None }, None).unwrap_err().reject_message.contains("INSUFFICIENT_OUTPUT_AMOUNT: 1_197_438_008"));
    assert_eq!(default.request_trace_get(13).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(21).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(18).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(15).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(13).unwrap(), None); // 👁︎
    assert_eq!(default.pair_swap_by_loan(TokenPairSwapByLoanArgs { from: account(default_identity), loan: nat(20_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }, SwapTokenPair { token: (token_ck_usdt_canister_id, token_ck_eth_canister_id), amm: "swap_v2_0.3%".to_string() }, SwapTokenPair { token: (token_ck_eth_canister_id, token_sns_icx_canister_id), amm: "swap_v2_0.3%".to_string() }, ], to: account(bob_identity), deadline: None, created: None, memo: None }, None).unwrap(), TokenPairSwapTokensResult::Ok(TokenPairSwapTokensSuccess { amounts: vec![nat(20_000), nat(388_079), nat(1_934_571_943_713), nat(38_574)] }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(13).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_sns_icx_canister_id, token_b: token_ck_usdt_canister_id, amm: archive_swap::Amm::SwapV2H1, from: archive_swap_account(canister_id), to: archive_swap::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, amount_a: nat(20_000), amount_b: nat(388_079) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(14).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, block_timestamp: 0, supply: nat(44_721_359_549), reserve0: nat(10_102_050_607), reserve1: nat(197_999_611_921), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(15).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_ck_usdt_canister_id, token_b: token_ck_eth_canister_id, amm: archive_swap::Amm::SwapV2T3, from: archive_swap::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, to: archive_swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, amount_a: nat(388_079), amount_b: nat(1_934_571_943_713) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(16).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, block_timestamp: 0, supply: nat(894_427_190_999_915), reserve0: nat(1_999_998_065_428_056_287), reserve1: nat(400_000_388_079), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(17).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_ck_eth_canister_id, token_b: token_sns_icx_canister_id, amm: archive_swap::Amm::SwapV2T3, from: archive_swap::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, to: archive_swap_account(bob_identity), amount_a: nat(1_934_571_943_713), amount_b: nat(38_574) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(18).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_eth_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, block_timestamp: 0, supply: nat(14_142_135_623_730), reserve0: nat(1_999_961_426), reserve1: nat(100_001_934_571_943_713), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(19).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(13).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(14).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(15).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(16).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(17).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(18).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(19).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(18).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_canister_id, from: archive_token_account(canister_id), amount: nat(20_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) } }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(19).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, amount: nat(388_079), to: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(20).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }, amount: nat(1_934_571_943_713), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(21).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }, amount: nat(38_574), to: archive_token_account(bob_identity), fee: None }); // 👁︎
    assert_token_block_withdraw(archive_token.sender(default_identity).get_block(22).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_canister_id, from: archive_token_account(bob_identity), amount: nat(20_000), to: archive_token_account(canister_id) }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(23).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(18).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(19).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(20).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(21).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(22).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(23).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[0].1, format!("*TokenLoan* `token:[{}], from:({}.), to:({}.{}), amount:20_000`", token_sns_icx_canister_id.to_text(), canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.{}), amount:388_079, done:388_079`", token_ck_usdt_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[2].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_1%), from:({}.), to:({}.{}), pay_amount:20_000, got_amount:388_079`", token_sns_icx_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[4].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.{}), amount:1_934_571_943_713, done:1_934_571_943_713`", token_ck_eth_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[5].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_0.3%), from:({}.{}), to:({}.{}), pay_amount:388_079, got_amount:1_934_571_943_713`", token_ck_usdt_canister_id.to_text(), token_ck_eth_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[7].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:38_574, done:38_574`", token_sns_icx_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount), bob_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[8].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_0.3%), from:({}.{}), to:({}.), pay_amount:1_934_571_943_713, got_amount:38_574`", token_ck_eth_canister_id.to_text(), token_sns_icx_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_eth_subaccount), bob_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(13).unwrap().unwrap().traces[10].1, format!("*TokenRepay* `token:[{}], from:({}.), to:({}.), amount:20_000`", token_sns_icx_canister_id.to_text(), bob_identity.to_text(), canister_id.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(14).unwrap(), None); // 👁︎
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(),                                                                               vec![(token_sns_icx_canister_id, nat( 7_897_969_393)), (token_ck_eth_canister_id, nat(  900_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(202_000_000_000))]);
  //assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_102_030_607)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(198_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_sns_icx_canister_id, nat(10_102_050_607)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(197_999_611_921))]); // +20_000,                   , -388_079
  //assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat(             0)), (token_ck_eth_canister_id, nat(2_000_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(400_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat(             0)), (token_ck_eth_canister_id, nat(1_999_998_065_428_056_287)), (token_ck_usdt_canister_id, nat(400_000_388_079))]); //        , -1_934_571_943_713, +388_079
  //assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat( 2_000_000_000)), (token_ck_eth_canister_id, nat(  100_000_000_000_000_000)), (token_ck_usdt_canister_id, nat(              0))]);
    assert_tokens_balance(default.tokens_balance_by(Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_eth_subaccount.clone().into()) }).unwrap(),  vec![(token_sns_icx_canister_id, nat( 1_999_961_426)), (token_ck_eth_canister_id, nat(  100_001_934_571_943_713)), (token_ck_usdt_canister_id, nat(              0))]); // -38_574, +1_934_571_943_713,
  //assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(),                                                                               vec![(token_sns_icx_canister_id, nat(             0)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(              0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(),                                                                               vec![(token_sns_icx_canister_id, nat(        18_574)), (token_ck_eth_canister_id, nat(                        0)), (token_ck_usdt_canister_id, nat(              0))]); // +38_574-20_000,

    assert_pool_balances_cover_reserves(&default);

    // 🚩 2.6 business pair swap with deposit and withdraw
    assert_ledger_prechecks(&default, token_sns_icx_canister_id, token_ck_usdt_canister_id);
    assert!(default.pair_swap_with_deposit_and_withdraw(TokenPairSwapWithDepositAndWithdrawArgs { from: account(default_identity), deposit_amount_without_fee: nat(20_000_000_000_000), amount_out_min: nat(20_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), created: None, memo: None, deadline: None, withdraw_fee: None, deposit_fee: None }).unwrap_err().reject_message.contains("INSUFFICIENT_OUTPUT_AMOUNT: 197_898_643_127")); // 👁︎
    assert!(default.pair_swap_with_deposit_and_withdraw(TokenPairSwapWithDepositAndWithdrawArgs { from: account(default_identity), deposit_amount_without_fee: nat(2_000_000_000), amount_out_min: nat(20_000_000_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), created: None, memo: None, deadline: None, withdraw_fee: None, deposit_fee: None }).unwrap_err().reject_message.contains("INSUFFICIENT_OUTPUT_AMOUNT: 32_448_070_642")); // 👁︎
    assert_eq!(default.pair_swap_with_deposit_and_withdraw(TokenPairSwapWithDepositAndWithdrawArgs { from: account(default_identity), deposit_amount_without_fee: nat(20_000_000_000_000), amount_out_min: nat(20_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), created: None, memo: None, deadline: None, withdraw_fee: None, deposit_fee: None }).unwrap().0, TokenChangedResult::Err(BusinessError::TransferFromError(TransferFromError::InsufficientAllowance{ allowance: nat(79_999_900_000) }))); // 👁︎
    assert_eq!(token_sns_icx.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(979_999_800_000));
    assert_eq!(token_ck_usdt.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(99_199_999_980_000));
    assert_eq!(default.pair_swap_with_deposit_and_withdraw(TokenPairSwapWithDepositAndWithdrawArgs { from: account(default_identity), deposit_amount_without_fee: nat(200_000_000), amount_out_min: nat(20_000_000), path: vec![SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".to_string() }], to: account(default_identity), created: None, memo: None, deadline: None, withdraw_fee: None, deposit_fee: None }).unwrap(), (TokenChangedResult::Ok(nat(3)), Some(TokenPairSwapTokensResult::Ok(TokenPairSwapTokensSuccess { amounts: vec![nat(200_000_000), nat(3_806_187_431)] })), Some(TokenChangedResult::Ok(nat(3))))); // 👁︎
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_swap_block_pair_swap(archive_swap.sender(default_identity).get_block(19).unwrap().unwrap(), archive_swap::PairSwapToken { token_a: token_sns_icx_canister_id, token_b: token_ck_usdt_canister_id, amm: archive_swap::Amm::SwapV2H1, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), amount_a: nat(200_000_000), amount_b: nat(3_806_187_431) }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(20).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_sns_icx_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2H1 }, block_timestamp: 0, supply: nat(44_721_359_549), reserve0: nat(10_302_050_607), reserve1: nat(194_193_424_490), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(21).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(19).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(20).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(21).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_token_block_deposit(archive_token.sender(default_identity).get_block(23).unwrap().unwrap(), archive_token::DepositToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(200_000_000), to: archive_token_account(default_identity) }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(24).unwrap().unwrap(), archive_token::TransferToken { token: token_sns_icx_canister_id, from: archive_token_account(default_identity), amount: nat(200_000_000), to: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(25).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_sns_icx_token_ck_usdt_subaccount.clone().into()) }, amount: nat(3_806_187_431), to: archive_token_account(default_identity), fee: None }); // 👁︎
    assert_token_block_withdraw(archive_token.sender(default_identity).get_block(26).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_usdt_canister_id, from: archive_token_account(default_identity), amount: nat(3_806_187_431), to: archive_token_account(default_identity) }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(27).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(23).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(24).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(25).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(26).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(27).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(14).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:200_000_000, height:3`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(15).unwrap().unwrap().traces[0].1, format!("*TokenTransfer* `token:[{}], from:({}.), to:({}.{}), amount:200_000_000, done:200_000_000`", token_sns_icx_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount))); // 👁︎
    assert_eq!(default.request_trace_get(15).unwrap().unwrap().traces[1].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:3_806_187_431, done:3_806_187_431`", token_ck_usdt_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_sns_icx_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(15).unwrap().unwrap().traces[2].1, format!("*TokenPairSwap* `swap_pair:([{}],[{}],swap_v2_1%), from:({}.), to:({}.), pay_amount:200_000_000, got_amount:3_806_187_431`", token_sns_icx_canister_id.to_text(), token_ck_usdt_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(16).unwrap().unwrap().traces[0].1, format!("*Withdraw* `token:[{}], from:({}.), to:({}.), amount:3_806_187_431, height:3`", token_ck_usdt_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(token_sns_icx.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(979_799_700_000));
    assert_eq!(token_ck_usdt.sender(default_identity).icrc1_balance_of(icrc2_account(default_identity)).unwrap(), nat(99_203_806_157_431));

    // 🚩 2.7 business pair liquidity remove
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[1].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_302_050_607".to_string(), reserve1: "194_193_424_490".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[2].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "894_427_190_999_915".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "1_999_998_065_428_056_287".to_string(), reserve1: "400_000_388_079".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "14_142_135_623_730".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "1_999_961_426".to_string(), reserve1: "100_001_934_571_943_713".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(894_427_190_999_915)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(44_721_359_549)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(14_142_135_623_730))]);
    assert_tokens_balance(  alice.tokens_balance_of(account(  alice_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(             0)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(                 0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(             0)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(                 0))]);
    assert_eq!(default.pair_liquidity_remove(TokenPairLiquidityRemoveArgs { swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), liquidity_without_fee: nat(1_894_427_190_999_915), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityRemoveResult::Err(BusinessError::Liquidity("INSUFFICIENT_LIQUIDITY".to_string())));
    assert_eq!(default.pair_liquidity_remove(TokenPairLiquidityRemoveArgs { swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), liquidity_without_fee: nat(894_327_190_999_916), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityRemoveResult::Err(BusinessError::Liquidity("REMAIN_TOTAL_LIQUIDITY_TOO_SMALL".to_string())));
    assert_eq!(default.request_trace_get(17).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(27).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_token_get(28).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.block_token_get(29).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(27).unwrap(), None); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(28).unwrap(), None); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(29).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(21).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(21).unwrap(), None); // 👁︎
    assert_eq!(default.pair_liquidity_remove(TokenPairLiquidityRemoveArgs { swap_pair: SwapTokenPair { token: (token_ck_eth_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_0.3%".to_string() }, from: account(default_identity), to: account(default_identity), liquidity_without_fee: nat(494_427_190_999_915), amount_min: (nat(1), nat(1)), deadline:None, created: None, memo: None}, None).unwrap(), TokenPairLiquidityRemoveResult::Ok(TokenPairLiquidityRemoveSuccess { amount: (nat(1_105_571_739_595_014_231), nat(221_114_776_324)) }));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    // mint fee if fee_to set up
    assert_swap_block_pair_v2_burn(archive_swap.sender(default_identity).get_block(21).unwrap().unwrap(), archive_swap::SwapV2BurnToken { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, from: archive_swap_account(default_identity), to: archive_swap_account(default_identity), token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amount0: nat(1_105_571_739_595_014_231), amount1: nat(221_114_776_324), token: token_ck_eth_token_ck_usdt_dummy_canister_id, amount: nat(494_427_190_999_915), fee: None }); // 👁︎
    assert_swap_block_pair_v2_state(archive_swap.sender(default_identity).get_block(22).unwrap().unwrap(), archive_swap::SwapV2State { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, block_timestamp: 0, supply: nat(400_000_000_000_000), reserve0: nat(894_426_325_833_042_056), reserve1: nat(178_885_611_755), price_cumulative_exponent: 64, price0_cumulative: nat(0), price1_cumulative: nat(0) }); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(23).unwrap(), None); // 👁︎
    // mint fee if fee_to set up
    assert_eq!(default.block_swap_get(21).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(22).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(23).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    // mint fee if fee_to set up
    assert_token_block_withdraw(archive_token.sender(default_identity).get_block(27).unwrap().unwrap(), archive_token::DepositToken { token: token_ck_eth_token_ck_usdt_dummy_canister_id, from: archive_token_account(default_identity), amount: nat(494_427_190_999_915), to: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) } }); // 👁︎
    // deposit burn fee if fee_to set up
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(28).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into())}, amount: nat(1_105_571_739_595_014_231), to: archive_token_account(default_identity), fee: None }); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(29).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_usdt_canister_id, from: archive_token::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into())}, amount: nat(221_114_776_324), to: archive_token_account(default_identity), fee: None }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(30).unwrap(), None); // 👁︎
    // mint fee if fee_to set up
    assert_eq!(default.block_token_get(27).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    // deposit burn fee if fee_to set up
    assert_eq!(default.block_token_get(28).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(29).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(30).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    // mint fee if fee_to set up
    // mint fee if fee_to set up
    assert_eq!(default.request_trace_get(17).unwrap().unwrap().traces[1].1, format!("*PairLiquidityBurn(Withdraw)* `token:[{}], from[burned liquidity]:({}.), to[withdrawn 2 tokens]:({}.{}), amount:494_427_190_999_915, fee:None`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount))); // 👁︎
    // deposit burn fee if fee_to set up
    assert_eq!(default.request_trace_get(17).unwrap().unwrap().traces[2].1, format!("*PairLiquidityBurn* `token:[{}], from:({}.), amount:494_427_190_999_915`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(17).unwrap().unwrap().traces[3].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:1_105_571_739_595_014_231, done:1_105_571_739_595_014_231`", token_ck_eth_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(17).unwrap().unwrap().traces[4].1, format!("*TokenTransfer* `token:[{}], from:({}.{}), to:({}.), amount:221_114_776_324, done:221_114_776_324`", token_ck_usdt_canister_id.to_text(), canister_id.to_text(), hex::encode(&token_ck_eth_token_ck_usdt_subaccount), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(18).unwrap(), None); // 👁︎
    assert_swap_v2_market_maker(&alice.pair_query(TokenPairPool { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id, amm: "swap_v2_0.3%".to_string() }).unwrap().unwrap(), SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "400_000_000_000_000".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "894_426_325_833_042_056".to_string(), reserve1: "178_885_611_755".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_canister_id, nat(2_005_571_739_595_014_231)), (token_ck_usdt_canister_id, nat(423_114_776_324)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(400_000_000_000_000))]);
    assert_tokens_balance(default.tokens_balance_of(swap::Account { owner: canister_id, subaccount: Some(token_ck_eth_token_ck_usdt_subaccount.clone().into()) }).unwrap(), vec![(token_ck_eth_canister_id, nat(894_426_325_833_042_056)), (token_ck_usdt_canister_id, nat(178_885_611_755)), (token_ck_eth_token_ck_usdt_dummy_canister_id, nat(0))]);
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[1].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000".to_string(), decimals: 7, dummy_canister_id: token_sns_icx_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000".to_string(), total_supply: "44_721_359_549".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "10_302_050_607".to_string(), reserve1: "194_193_424_490".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "1/100".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[2].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "100_000_000".to_string(), decimals: 12, dummy_canister_id: token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), minimum_liquidity: "100_000_000_000".to_string(), total_supply: "400_000_000_000_000".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "894_426_325_833_042_056".to_string(), reserve1: "178_885_611_755".to_string(), subaccount: hex::encode(&token_ck_eth_token_ck_usdt_subaccount), price1_cumulative_last: "0".to_string(), token0: token_ck_eth_canister_id.to_text(), token1: token_ck_usdt_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_swap_v2_market_maker(&alice.pairs_query().unwrap()[0].1, SwapV2MarketMakerView { lp: PoolLpView::Inner(InnerLpView { fee: "1_000_000_000".to_string(), decimals: 13, dummy_canister_id: token_sns_icx_token_ck_eth_dummy_canister_id.to_text(), minimum_liquidity: "1_000_000_000_000".to_string(), total_supply: "14_142_135_623_730".to_string() }), price_cumulative_exponent: 64, block_timestamp_last: 0, reserve0: "1_999_961_426".to_string(), reserve1: "100_001_934_571_943_713".to_string(), subaccount: hex::encode(&token_sns_icx_token_ck_eth_subaccount), price1_cumulative_last: "0".to_string(), token0: token_sns_icx_canister_id.to_text(), token1: token_ck_eth_canister_id.to_text(), fee_rate: "3/1000".to_string(), k_last: "0".to_string(), protocol_fee: None, price0_cumulative_last: "0".to_string() });
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(400_000_000_000_000)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(44_721_359_549)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(14_142_135_623_730))]);
    assert_tokens_balance(  alice.tokens_balance_of(account(  alice_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(             0)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(                 0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0)), (token_sns_icx_token_ck_usdt_dummy_canister_id, nat(             0)), (token_sns_icx_token_ck_eth_dummy_canister_id, nat(                 0))]);

    // 🚩 2.8 business pair liquidity transfer
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(400_000_000_000_000))]);
    assert_tokens_balance(  alice.tokens_balance_of(account(  alice_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0))]);
    assert_eq!(default.token_transfer(TokenTransferArgs { token: token_ck_eth_token_ck_usdt_dummy_canister_id, from: account(default_identity), transfer_amount_without_fee: nat(100_000_000_000_000), to: account(bob_identity), fee: None, created: None, memo: None }, None).unwrap(), TokenChangedResult::Ok(nat(100_000_000_000_000)));
    pic.tick(); // 🕰︎
    archive_swap.sender(canister_id).append_blocks(vec![]).unwrap(); // ! BUG
    assert_tokens_balance(default.tokens_balance_of(account(default_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(300_000_000_000_000))]);
    assert_tokens_balance(  alice.tokens_balance_of(account(  alice_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(                  0))]);
    assert_tokens_balance(    bob.tokens_balance_of(account(    bob_identity)).unwrap(), vec![(token_ck_eth_token_ck_usdt_dummy_canister_id, nat(100_000_000_000_000))]);
    assert_swap_block_pair_v2_transfer(archive_swap.sender(default_identity).get_block(23).unwrap().unwrap(), archive_swap::SwapV2TransferToken { pa: archive_swap::TokenPairAmm { pair: archive_swap::TokenPair { token0: token_ck_eth_canister_id, token1: token_ck_usdt_canister_id }, amm: archive_swap::Amm::SwapV2T3 }, token: token_ck_eth_token_ck_usdt_dummy_canister_id, from: archive_swap_account(default_identity), to: archive_swap_account(bob_identity), amount: nat(100_000_000_000_000), fee: None}); // 👁︎
    assert_eq!(archive_swap.sender(default_identity).get_block(24).unwrap(), None); // 👁︎
    assert_eq!(default.block_swap_get(23).unwrap(), QuerySwapBlockResult::Archive(archive_swap_canister_id)); // 👁︎
    assert_eq!(default.block_swap_get(24).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_token_block_transfer(archive_token.sender(default_identity).get_block(30).unwrap().unwrap(), archive_token::TransferToken { token: token_ck_eth_token_ck_usdt_dummy_canister_id, from: archive_token_account(default_identity), amount: nat(100_000_000_000_000), to: archive_token_account(bob_identity), fee: None }); // 👁︎
    assert_eq!(archive_token.sender(default_identity).get_block(31).unwrap(), None); // 👁︎
    assert_eq!(default.block_token_get(30).unwrap(), QueryTokenBlockResult::Archive(archive_token_canister_id)); // 👁︎
    assert_eq!(default.block_token_get(31).unwrap_err().reject_message.contains("invalid block height"), true); // 👁︎
    assert_eq!(default.request_trace_get(18).unwrap().unwrap().traces[0].1, format!("*Transfer* `token:[{}], from:({}.), to:({}.), amount:100_000_000_000_000, fee:None`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text(), bob_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(18).unwrap().unwrap().traces[1].1, format!("*Transfer(Swap)* `token:[{}], from:({}.), to:({}.), amount:100_000_000_000_000, fee:None`", token_ck_eth_token_ck_usdt_dummy_canister_id.to_text(), default_identity.to_text(), bob_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(19).unwrap(), None); // 👁︎

    // 🚩 3 test stable data
    assert_eq!(default.pause_replace(Some("reason".to_string())).unwrap(), ());
    assert_eq!(default.pause_query().unwrap(), true);
    pic.upgrade_canister(canister_id, WASM_MODULE.to_vec(), encode_one(None::<()>).unwrap(), Some(default_identity)).unwrap();
    assert_eq!(default.pause_replace(None).unwrap(), ());
    assert_eq!(default.pause_query().unwrap(), false);

    // 🚩 4 test archive-token
    assert_token_block_chain_view(&default.config_token_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_token_canister_id, length: 31, max_length: 100_000_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: Some(vec![default_identity]), max_memory_size_bytes: None, max_length: 100_000_000 }, next_block_index: 31, archived: vec![] });
    assert_token_archive_wasm_module(default.config_token_block_chain_query(BlockChainArgs::WasmModuleQuery).unwrap(), ARCHIVE_TOKEN_WASM_MODULE.to_vec());
    assert_token_archive_wasm_module(default.config_token_block_chain_update(BlockChainArgs::WasmModuleUpdate(serde_bytes::ByteBuf::from(vec![1, 2, 3]))).unwrap(), ARCHIVE_TOKEN_WASM_MODULE.to_vec());
    assert_token_archive_wasm_module(default.config_token_block_chain_query(BlockChainArgs::WasmModuleQuery).unwrap(), vec![1, 2, 3]);
    assert_token_current_archiving_max_length(default.config_token_block_chain_update(BlockChainArgs::CurrentArchivingMaxLengthUpdate(1000)).unwrap(), CurrentArchiving { canister_id: archive_token_canister_id, length: 31, max_length: 1_000, block_height_offset: 0 });
    assert_token_block_chain_view(&default.config_token_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_token_canister_id, length: 31, max_length: 1_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: Some(vec![default_identity]), max_memory_size_bytes: None, max_length: 1_000 }, next_block_index: 31, archived: vec![] });
    assert_token_archive_config_replace(default.config_token_block_chain_update(BlockChainArgs::NextArchiveCanisterConfigUpdate(NextArchiveCanisterConfig{ maintainers: Some(vec![bob_identity]), max_memory_size_bytes: Some(2_000_000), max_length: 10000 })).unwrap(), NextArchiveCanisterConfig { maintainers: Some(vec![default_identity]), max_memory_size_bytes: None, max_length: 1_000 });
    assert_token_block_chain_view(&default.config_token_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_token_canister_id, length: 31, max_length: 1_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: Some(vec![bob_identity]), max_memory_size_bytes: Some(2_000_000), max_length: 10_000 }, next_block_index: 31, archived: vec![] });
    assert_eq!(default.config_token_block_chain_update(BlockChainArgs::ArchivedCanisterMaintainersUpdate{ canister_id: archive_token_canister_id, maintainers: Some(vec![alice_identity]) }).unwrap(), swap::TokenBlockResult::Ok(swap::TokenBlockResponse::ArchivedCanisterMaintainers));
    match default.config_token_block_chain_update(BlockChainArgs::ArchivedCanisterMaxMemorySizeBytesUpdate {
        canister_id: archive_token_canister_id,
        max_memory_size_bytes: 300,
    }).unwrap() {
        swap::TokenBlockResult::Err(BusinessError::CallCanisterError(message)) => {
            let expected = format!("Error from Canister {archive_token_canister_id}: Canister called `ic0.trap` with message: '\
                Cannot set max_memory_size_bytes to 300, because it is lower than total_block_size 3805.'");
            assert!(message.contains(&expected), "{message}");
        }
        result => panic!("unexpected result: {result:?}"),
    }
    assert_eq!(default.config_token_block_chain_update(BlockChainArgs::ArchivedCanisterMaxMemorySizeBytesUpdate{ canister_id: archive_token_canister_id, max_memory_size_bytes: 3_000_000 }).unwrap(), swap::TokenBlockResult::Ok(swap::TokenBlockResponse::ArchivedCanisterMaxMemorySizeBytes));

    // 🚩 4.1 test archive-token
    assert_eq!(archive_token.sender(default_identity).get_blocks(archive_token::GetBlocksArgs{ start: 0, length: 100 }).unwrap_err().reject_message, "Only Maintainers are allowed to query data".to_string());
    assert_eq!(archive_token.sender(bob_identity).get_blocks(archive_token::GetBlocksArgs{ start: 0, length: 100 }).unwrap_err().reject_message, "Only Maintainers are allowed to query data".to_string());
    assert_token_get_blocks(archive_token.sender(alice_identity).get_blocks(archive_token::GetBlocksArgs{ start: 0, length: 100 }).unwrap(), 31);

    // 🚩 5 test archive-swap
    assert_swap_block_chain_view(&default.config_swap_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_swap_canister_id, length: 24, max_length: 100_000_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: None, max_memory_size_bytes: None, max_length: 100_000_000 }, next_block_index: 24, archived: vec![] });
    assert_swap_archive_wasm_module(default.config_swap_block_chain_query(BlockChainArgs::WasmModuleQuery).unwrap(), ARCHIVE_SWAP_WASM_MODULE.to_vec());
    assert_swap_archive_wasm_module(default.config_swap_block_chain_update(BlockChainArgs::WasmModuleUpdate(serde_bytes::ByteBuf::from(vec![1, 2, 3]))).unwrap(), ARCHIVE_SWAP_WASM_MODULE.to_vec());
    assert_swap_archive_wasm_module(default.config_swap_block_chain_query(BlockChainArgs::WasmModuleQuery).unwrap(), vec![1, 2, 3]);
    assert_swap_current_archiving_max_length(default.config_swap_block_chain_update(BlockChainArgs::CurrentArchivingMaxLengthUpdate(1000)).unwrap(), CurrentArchiving { canister_id: archive_swap_canister_id, length: 24, max_length: 1_000, block_height_offset: 0 });
    assert_swap_block_chain_view(&default.config_swap_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_swap_canister_id, length: 24, max_length: 1_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: None, max_memory_size_bytes: None, max_length: 1_000 }, next_block_index: 24, archived: vec![] });
    assert_swap_archive_config_replace(default.config_swap_block_chain_update(BlockChainArgs::NextArchiveCanisterConfigUpdate(NextArchiveCanisterConfig{ maintainers: Some(vec![bob_identity]), max_memory_size_bytes: Some(2_000_000), max_length: 10000 })).unwrap(), NextArchiveCanisterConfig { maintainers: None, max_memory_size_bytes: None, max_length: 1_000 });
    assert_swap_block_chain_view(&default.config_swap_block_chain_query(BlockChainArgs::BlockChainQuery).unwrap(), BlockChainView { current_archiving: Some(CurrentArchiving { canister_id: archive_swap_canister_id, length: 24, max_length: 1_000, block_height_offset: 0 }), latest_block_hash: vec![].into(), archive_config: NextArchiveCanisterConfig { maintainers: Some(vec![bob_identity]), max_memory_size_bytes: Some(2_000_000), max_length: 10_000 }, next_block_index: 24, archived: vec![] });
    assert_eq!(default.config_swap_block_chain_update(BlockChainArgs::ArchivedCanisterMaintainersUpdate{ canister_id: archive_swap_canister_id, maintainers: Some(vec![alice_identity]) }).unwrap(), swap::SwapBlockResult::Ok(swap::SwapBlockResponse::ArchivedCanisterMaintainers));
    match default.config_swap_block_chain_update(BlockChainArgs::ArchivedCanisterMaxMemorySizeBytesUpdate {
        canister_id: archive_swap_canister_id,
        max_memory_size_bytes: 300,
    }).unwrap() {
        swap::SwapBlockResult::Err(BusinessError::CallCanisterError(message)) => {
            let expected = format!("Error from Canister {archive_swap_canister_id}: Canister called `ic0.trap` with message: '\
                Cannot set max_memory_size_bytes to 300, because it is lower than total_block_size 3921.'");
            assert!(message.contains(&expected), "{message}");
        }
        result => panic!("unexpected result: {result:?}"),
    }
    assert_eq!(default.config_swap_block_chain_update(BlockChainArgs::ArchivedCanisterMaxMemorySizeBytesUpdate{ canister_id: archive_swap_canister_id, max_memory_size_bytes: 3_000_000 }).unwrap(), swap::SwapBlockResult::Ok(swap::SwapBlockResponse::ArchivedCanisterMaxMemorySizeBytes));

    // 🚩 5.1 test archive-swap
    assert_eq!(archive_swap.sender(bob_identity).get_blocks(archive_swap::GetBlocksArgs{ start: 0, length: 100 }).unwrap_err().reject_message, "Only Maintainers are allowed to query data".to_string());
    assert_eq!(alice.config_swap_block_chain_update(BlockChainArgs::ArchivedCanisterMaintainersUpdate{ canister_id: archive_swap_canister_id, maintainers: None }).unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.config_swap_block_chain_update(BlockChainArgs::ArchivedCanisterMaintainersUpdate{ canister_id: archive_swap_canister_id, maintainers: None }).unwrap(), swap::SwapBlockResult::Ok(swap::SwapBlockResponse::ArchivedCanisterMaintainers));
    assert_swap_get_blocks(archive_swap.sender(bob_identity).get_blocks(archive_swap::GetBlocksArgs{ start: 0, length: 100 }).unwrap(), 24);

    // 🚩 6 test request trace
    assert_eq!(bob.request_trace_index_get().unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.request_trace_index_get().unwrap(), (0, 19));
    assert_eq!(alice.request_trace_get(0).unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.request_trace_get(0).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:5_000_000_000_000_000_000, height:4`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(bob.request_trace_remove(0).unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.request_trace_remove(10).unwrap_err().reject_message.contains("must remove min request index: 0"), true);
    assert_eq!(default.request_trace_remove(0).unwrap().unwrap().traces[0].1, format!("*Deposit* `token:[{}], from:({}.), to:({}.), amount:5_000_000_000_000_000_000, height:4`", token_ck_eth_canister_id.to_text(), default_identity.to_text(), default_identity.to_text())); // 👁︎
    assert_eq!(default.request_trace_get(0).unwrap(), None); // 👁︎
    assert_eq!(bob.request_trace_index_get().unwrap_err().reject_message, "Permission 'BusinessConfigMaintaining' is required".to_string());
    assert_eq!(default.request_trace_index_get().unwrap(), (1, 18));
    assert_eq!(default.request_trace_remove(10).unwrap_err().reject_message.contains("must remove min request index: 1"), true);

    // 🚩 7 test maintain cycles
    assert_eq!(archive_token.sender(default_identity).wallet_balance().unwrap() < nat(INIT_CYCLES as u64), true);
    assert_eq!(archive_swap.sender(default_identity).wallet_balance().unwrap() < nat(INIT_CYCLES as u64), true);
    assert_eq!(default.schedule_trigger().unwrap(), ());
    assert_eq!(archive_token.sender(default_identity).wallet_balance().unwrap() > nat(INIT_CYCLES as u64), true);
    assert_eq!(archive_swap.sender(default_identity).wallet_balance().unwrap() > nat(INIT_CYCLES as u64), true);

    assert_rejects_system_recipients(&default);

    // The router may still send the intermediate output directly to the next pool.
    let to = account(bob_identity);
    let before = default.token_balance_by(token_ck_eth_canister_id, to.clone()).unwrap();
    let result = default.pair_swap_exact_tokens_for_tokens(TokenPairSwapExactTokensForTokensArgs {
        from: account(default_identity),
        to: to.clone(),
        amount_in: nat(1_000_000),
        amount_out_min: nat(1),
        path: vec![
            SwapTokenPair { token: (token_sns_icx_canister_id, token_ck_usdt_canister_id), amm: "swap_v2_1%".into() },
            SwapTokenPair { token: (token_ck_usdt_canister_id, token_ck_eth_canister_id), amm: "swap_v2_0.3%".into() },
        ],
        deadline: None,
        created: None,
        memo: None,
    }, None).unwrap();
    let TokenPairSwapTokensResult::Ok(success) = result else { panic!("Multi-hop swap failed: {result:?}") };
    assert_eq!(success.amounts.len(), 3);
    assert_eq!(default.token_balance_by(token_ck_eth_canister_id, to).unwrap(), before + success.amounts[2].clone());
    assert_pool_balances_cover_reserves(&default);
}

fn assert_ledger_prechecks(service: &swap::Service<'_>, input: Principal, output: Principal) {
    use swap::*;

    let account = Account {
        owner: service.sender,
        subaccount: None,
    };
    let balances = || {
        let mut balances = service.tokens_balance_of(account.clone()).unwrap();
        balances.sort_by_key(|(id, _)| *id);
        balances
    };
    let before = balances();
    let pools = service.pairs_query_raw().unwrap();
    let traces = service.request_trace_index_get().unwrap();
    let input_fee = service.token_query(input).unwrap().unwrap().fee;
    let output_fee = service.token_query(output).unwrap().unwrap().fee;
    let withdraw = |token, fee| TokenWithdrawArgs {
        token,
        from: account.clone(),
        to: account.clone(),
        withdraw_amount_without_fee: 1_000_000u64.into(),
        fee,
        memo: None,
        created: None,
    };
    // The lock helper checks the retry limit on entry. Reaching it would trap
    // instead of returning the expected validation error.
    let invalid_retries = Some(10);
    let reject_before_lock = |invalid: TokenWithdrawArgs, error: BusinessError| {
        assert_eq!(
            service.token_withdraw(invalid.clone(), invalid_retries).unwrap(),
            TokenChangedResult::Err(error.clone())
        );
        let batch = TokenWithdrawManyArgs {
            args: vec![withdraw(output, Some(output_fee.clone())), invalid],
        };
        assert_eq!(
            service.token_withdraw_many(batch, invalid_retries).unwrap(),
            ManyTokenChangedResult::Err(error)
        );
    };

    let balance = service.token_balance_of(input, account.clone()).unwrap();
    let mut exact = withdraw(input, Some(input_fee.clone()));
    exact.withdraw_amount_without_fee = balance.clone() - input_fee.clone();
    assert!(
        service
            .token_withdraw(exact.clone(), invalid_retries)
            .unwrap_err()
            .reject_message
            .contains("Too many retries")
    );
    for fee in [None, Some(input_fee.clone())] {
        // The balance covers the withdrawal, but falls one unit short of the total.
        let mut short = withdraw(input, fee);
        short.withdraw_amount_without_fee = exact.withdraw_amount_without_fee.clone() + 1u64;
        reject_before_lock(
            short,
            BusinessError::InsufficientBalance {
                token: input,
                balance: balance.clone(),
            },
        );
    }

    for fee in [0u64, 1] {
        let bad_fee = Some(Nat::from(fee));
        let error = BusinessError::BadTransferFee {
            expected_fee: input_fee.clone(),
        };
        let deposit = TokenDepositArgs {
            token: input,
            from: account.clone(),
            to: account.clone(),
            deposit_amount_without_fee: 1_000_000u64.into(),
            fee: bad_fee.clone(),
            memo: None,
            created: None,
        };
        assert_eq!(
            service.token_deposit(deposit, None).unwrap(),
            TokenChangedResult::Err(error.clone())
        );
        reject_before_lock(withdraw(input, bad_fee.clone()), error);

        // Both entry points must reject either invalid fee before the deposit.
        for (deposit_fee, withdraw_fee, expected_fee) in [
            (bad_fee.clone(), None, input_fee.clone()),
            (Some(input_fee.clone()), bad_fee, output_fee.clone()),
        ] {
            let args = TokenPairSwapWithDepositAndWithdrawArgs {
                from: account.clone(),
                to: account.clone(),
                deposit_amount_without_fee: 200_000_000u64.into(),
                amount_out_min: 20_000_000u64.into(),
                path: vec![SwapTokenPair {
                    token: (input, output),
                    amm: "swap_v2_1%".into(),
                }],
                deposit_fee,
                withdraw_fee,
                deadline: None,
                memo: None,
                created: None,
            };
            let rejected = (
                TokenChangedResult::Err(BusinessError::BadTransferFee { expected_fee }),
                None,
                None,
            );
            assert_eq!(
                service.pair_swap_with_deposit_and_withdraw(args.clone()).unwrap(),
                rejected
            );
            assert_eq!(
                service.pair_swap_with_deposit_and_withdraw_async(args).unwrap(),
                rejected
            );
        }
    }
    assert_eq!(balances(), before);
    assert_eq!(service.pairs_query_raw().unwrap(), pools);
    assert_eq!(service.request_trace_index_get().unwrap(), traces);
}

fn assert_pool_balances_cover_reserves(service: &swap::Service<'_>) {
    use swap::*;

    let pools = service.pairs_query_raw().unwrap();
    assert_eq!(pools.len(), 3);
    for (_, MarketMaker::SwapV2(pool)) in pools {
        let account = Account {
            owner: service.pocket.canister_id,
            subaccount: Some(pool.subaccount),
        };
        assert!(service.token_balance_by(pool.token0, account.clone()).unwrap() >= pool.reserve0);
        assert!(service.token_balance_by(pool.token1, account).unwrap() >= pool.reserve1);
    }
}

fn assert_rejects_system_recipients(service: &swap::Service<'_>) {
    use swap::*;

    let pools = service.pairs_query_raw().unwrap();
    let (pair, MarketMaker::SwapV2(pool)) = &pools[0];
    let swap_pair = SwapTokenPair {
        token: (pair.token0, pair.token1),
        amm: pair.amm.clone(),
    };
    let from = Account {
        owner: service.sender,
        subaccount: None,
    };
    let balances = |account: &Account| {
        let mut balances = service.tokens_balance_by(account.clone()).unwrap();
        balances.sort_by_key(|(token, _)| *token);
        balances
    };
    let before = balances(&from);
    let traces = service.request_trace_index_get().unwrap();
    let invalid_to = BusinessError::Swap("INVALID_TO".into());
    for subaccount in [None, Some(pool.subaccount.clone())] {
        let to = Account {
            owner: service.pocket.canister_id,
            subaccount,
        };
        let recipient_before = balances(&to);
        let exact_in = TokenPairSwapExactTokensForTokensArgs {
            from: from.clone(),
            to: to.clone(),
            amount_in: 1_000_000u64.into(),
            amount_out_min: 1u64.into(),
            path: vec![swap_pair.clone()],
            deadline: None,
            created: None,
            memo: None,
        };
        let exact_out = TokenPairSwapTokensForExactTokensArgs {
            from: from.clone(),
            to: to.clone(),
            amount_in_max: 1_000_000u64.into(),
            amount_out: 1u64.into(),
            path: vec![swap_pair.clone()],
            deadline: None,
            created: None,
            memo: None,
        };
        let loan = TokenPairSwapByLoanArgs {
            from: from.clone(),
            to: to.clone(),
            loan: 20_000u64.into(),
            path: vec![swap_pair.clone()],
            deadline: None,
            created: None,
            memo: None,
        };
        let rejected_swap = TokenPairSwapTokensResult::Err(invalid_to.clone());
        assert_eq!(
            service.pair_swap_exact_tokens_for_tokens(exact_in, None).unwrap(),
            rejected_swap
        );
        assert_eq!(
            service.pair_swap_tokens_for_exact_tokens(exact_out, None).unwrap(),
            rejected_swap
        );
        assert_eq!(service.pair_swap_by_loan(loan, None).unwrap(), rejected_swap);

        let add = TokenPairLiquidityAddArgs {
            from: from.clone(),
            to: to.clone(),
            swap_pair: swap_pair.clone(),
            amount_desired: (1_000_000u64.into(), 1_000_000u64.into()),
            amount_min: Default::default(),
            liquidity_min: None,
            deadline: None,
            created: None,
            memo: None,
        };
        assert_eq!(
            service.pair_liquidity_add(add, None).unwrap(),
            TokenPairLiquidityAddResult::Err(invalid_to.clone())
        );
        let remove = TokenPairLiquidityRemoveArgs {
            from: from.clone(),
            to: to.clone(),
            swap_pair: swap_pair.clone(),
            liquidity_without_fee: 1_000_000u64.into(),
            amount_min: Default::default(),
            deadline: None,
            created: None,
            memo: None,
        };
        let rejected_remove = TokenPairLiquidityRemoveResult::Err(invalid_to.clone());
        assert_eq!(
            service.pair_liquidity_remove(remove.clone(), None).unwrap(),
            rejected_remove
        );
        assert_eq!(
            service.pair_liquidity_remove_and_withdraw(remove.clone()).unwrap(),
            (rejected_remove.clone(), None)
        );
        assert_eq!(
            service.pair_liquidity_remove_and_withdraw_async(remove).unwrap(),
            (rejected_remove, None)
        );

        let deposit = TokenPairSwapWithDepositAndWithdrawArgs {
            from: from.clone(),
            to: to.clone(),
            deposit_amount_without_fee: 1_000_000u64.into(),
            deposit_fee: None,
            withdraw_fee: None,
            amount_out_min: 1u64.into(),
            path: vec![swap_pair.clone()],
            deadline: None,
            created: None,
            memo: None,
        };
        let rejected_deposit = (TokenChangedResult::Err(invalid_to.clone()), None, None);
        assert_eq!(
            service.pair_swap_with_deposit_and_withdraw(deposit.clone()).unwrap(),
            rejected_deposit
        );
        assert_eq!(
            service.pair_swap_with_deposit_and_withdraw_async(deposit).unwrap(),
            rejected_deposit
        );

        assert_eq!(balances(&from), before);
        assert_eq!(balances(&to), recipient_before);
        assert_eq!(service.pairs_query_raw().unwrap(), pools);
        assert_eq!(service.request_trace_index_get().unwrap(), traces);
    }
}

fn deploy_icrc2<'a>(
    pic: &'a PocketIc,
    sender: Principal,
    canister_id: Principal,
    symbol: &str,
    decimals: u8,
    transfer_fee: u64,
    initial_balances: Vec<(Principal, u64)>,
    fee_collector: Principal,
) -> icrc2::PocketedCanisterId<'a> {
    use icrc2::*;

    pic.create_canister_with_id(Some(sender), None, canister_id).unwrap();
    pic.add_cycles(canister_id, INIT_CYCLES);
    pic.install_canister(
        canister_id,
        ICRC2_WASM_MODULE.to_vec(),
        encode_one(LedgerArgument::Init(InitArgs {
            token_name: symbol.to_string(),
            token_symbol: symbol.to_string(),
            decimals: Some(decimals),
            transfer_fee: Nat::from(transfer_fee),
            metadata: vec![],
            minting_account: Account {
                owner: Principal::from_text("aaaaa-aa").unwrap(),
                subaccount: None,
            },
            initial_balances: initial_balances
                .into_iter()
                .map(|(owner, balance)| {
                    (
                        Account {
                            owner,
                            subaccount: None,
                        },
                        Nat::from(balance),
                    )
                })
                .collect(),
            fee_collector_account: Some(Account {
                owner: fee_collector,
                subaccount: None,
            }),
            archive_options: ArchiveOptions {
                num_blocks_to_archive: 1000,
                max_transactions_per_response: None,
                trigger_threshold: 1000,
                more_controller_ids: None,
                max_message_size_bytes: None,
                cycles_for_archive_creation: None,
                node_max_memory_size_bytes: None,
                controller_id: Principal::from_text("aaaaa-aa").unwrap(),
            },
            max_memo_length: None,
            feature_flags: Some(FeatureFlags { icrc2: true }),
        }))
        .unwrap(),
        Some(sender),
    );

    icrc2::PocketedCanisterId::new(canister_id, &pic)
}

fn print_backtrace() {
    let backtraces = format!("{}", std::backtrace::Backtrace::force_capture());
    let backtraces = backtraces.split('\n').collect::<Vec<_>>();
    let position = backtraces.iter().position(|b| b.contains("5: ")).unwrap();
    eprintln!("{}", backtraces[position + 1]);
}

fn assert_token_block_deposit(block: archive_token::TokenBlock, deposit: archive_token::DepositToken) {
    print_backtrace();
    if let archive_token::TokenOperation::Deposit(deposit_token) = block.transaction.operation {
        return assert_eq!(deposit_token, deposit);
    }
    panic!("Expected DepositToken, got {:?}", block);
}
fn assert_token_block_withdraw(block: archive_token::TokenBlock, withdraw: archive_token::DepositToken) {
    print_backtrace();
    if let archive_token::TokenOperation::Withdraw(withdraw_token) = block.transaction.operation {
        return assert_eq!(withdraw_token, withdraw);
    }
    panic!("Expected WithdrawToken, got {:?}", block);
}
fn assert_token_block_transfer(block: archive_token::TokenBlock, transfer: archive_token::TransferToken) {
    print_backtrace();
    if let archive_token::TokenOperation::Transfer(transfer_token) = block.transaction.operation {
        return assert_eq!(transfer_token, transfer);
    }
    panic!("Expected TransferToken, got {:?}", block);
}

fn assert_tokens_balance(balances: Vec<(Principal, Nat)>, required: Vec<(Principal, Nat)>) {
    for r in required {
        if !balances.contains(&r) {
            print_backtrace();
            if let Some((p, b)) = balances.iter().find(|(p, _)| *p == r.0) {
                panic!(
                    "Expected balance ({}, {}) but got ({}, {b})",
                    r.0.to_text(),
                    r.1,
                    p.to_text(),
                );
            } else {
                panic!(
                    "Expected balance ({}, {}) but not found, got {balances:?}",
                    r.0.to_text(),
                    r.1,
                );
            }
        }
    }
}
#[allow(irrefutable_let_patterns)]
fn assert_swap_v2_market_maker(view: &swap::MarketMakerView, required: swap::SwapV2MarketMakerView) {
    print_backtrace();
    if let swap::MarketMakerView::SwapV2(s) = view {
        assert_eq!(s.subaccount, required.subaccount);
        assert_eq!(s.fee_rate, required.fee_rate);
        assert_eq!(s.token0, required.token0);
        assert_eq!(s.token1, required.token1);
        assert_eq!(s.reserve0, required.reserve0);
        assert_eq!(s.reserve1, required.reserve1);
        // assert_eq!(s.block_timestamp_last, required.block_timestamp_last);
        assert_eq!(s.price_cumulative_exponent, required.price_cumulative_exponent);
        // assert_eq!(s.price0_cumulative_last, required.price0_cumulative_last);
        // assert_eq!(s.price1_cumulative_last, required.price1_cumulative_last);
        assert_eq!(s.k_last, required.k_last);
        assert_eq!(s.lp, required.lp);
        assert_eq!(s.protocol_fee, required.protocol_fee);
    } else {
        panic!("Expected swap v2, got {view:?}");
    }
}

fn assert_swap_block_pair_create(block: archive_swap::SwapBlock, create: archive_swap::PairCreate) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::Create(c)) = block.transaction.operation {
        return assert_eq!(c, create);
    }
    panic!("Expected PairCreate, got {:?}", block);
}
fn assert_swap_block_pair_swap(block: archive_swap::SwapBlock, swap: archive_swap::PairSwapToken) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::Swap(s)) = block.transaction.operation {
        return assert_eq!(s, swap);
    }
    panic!("Expected PairSwapToken, got {:?}", block);
}
fn assert_swap_block_pair_v2_mint(block: archive_swap::SwapBlock, mint: archive_swap::SwapV2MintToken) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::SwapV2(
        archive_swap::SwapV2Operation::Mint(m),
    )) = block.transaction.operation
    {
        return assert_eq!(m, mint);
    }
    panic!("Expected SwapV2MintToken, got {:?}", block);
}
fn assert_swap_block_pair_v2_state(block: archive_swap::SwapBlock, state: archive_swap::SwapV2State) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::SwapV2(
        archive_swap::SwapV2Operation::State(s),
    )) = block.transaction.operation
    {
        assert_eq!(s.pa, state.pa);
        // assert_eq!(s.block_timestamp, state.block_timestamp);
        assert_eq!(s.supply, state.supply);
        assert_eq!(s.reserve0, state.reserve0);
        assert_eq!(s.reserve1, state.reserve1);
        assert_eq!(s.price_cumulative_exponent, state.price_cumulative_exponent);
        // assert_eq!(s.price0_cumulative, state.price0_cumulative);
        // assert_eq!(s.price1_cumulative, state.price1_cumulative);
    } else {
        panic!("Expected SwapV2State, got {:?}", block);
    }
}
fn assert_swap_block_pair_v2_burn(block: archive_swap::SwapBlock, burn: archive_swap::SwapV2BurnToken) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::SwapV2(
        archive_swap::SwapV2Operation::Burn(b),
    )) = block.transaction.operation
    {
        return assert_eq!(b, burn);
    }
    panic!("Expected SwapV2BurnToken, got {:?}", block);
}
#[allow(unused)]
fn assert_swap_block_pair_v2_mint_fee(block: archive_swap::SwapBlock, fee: archive_swap::SwapV2MintFeeToken) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::SwapV2(
        archive_swap::SwapV2Operation::MintFee(f),
    )) = block.transaction.operation
    {
        return assert_eq!(f, fee);
    }
    panic!("Expected SwapV2MintFeeToken, got {:?}", block);
}
#[allow(unused)]
fn assert_swap_block_pair_v2_transfer(block: archive_swap::SwapBlock, transfer: archive_swap::SwapV2TransferToken) {
    print_backtrace();
    if let archive_swap::SwapOperation::Pair(archive_swap::PairOperation::SwapV2(
        archive_swap::SwapV2Operation::Transfer(t),
    )) = block.transaction.operation
    {
        return assert_eq!(t, transfer);
    }
    panic!("Expected SwapV2TransferToken, got {:?}", block);
}

fn assert_token_block_chain_view(view: &swap::TokenBlockResult, required: swap::BlockChainView) {
    print_backtrace();
    if let swap::TokenBlockResult::Ok(swap::TokenBlockResponse::BlockChain(s)) = view {
        assert_eq!(s.current_archiving, required.current_archiving);
        // assert_eq!(s.latest_block_hash, required.latest_block_hash);
        assert_eq!(s.archive_config, required.archive_config);
        assert_eq!(s.next_block_index, required.next_block_index);
        assert_eq!(s.archived, required.archived);
    } else {
        panic!("Expected BlockChainView, got {view:?}");
    }
}
fn assert_token_archive_wasm_module(view: swap::TokenBlockResult, required: Vec<u8>) {
    print_backtrace();
    if let swap::TokenBlockResult::Ok(swap::TokenBlockResponse::WasmModule(s)) = view {
        return assert_eq!(s.unwrap(), serde_bytes::ByteBuf::from(required));
    }
    panic!("Expected WasmModule, got {view:?}");
}
fn assert_token_current_archiving_max_length(view: swap::TokenBlockResult, required: swap::CurrentArchiving) {
    print_backtrace();
    if let swap::TokenBlockResult::Ok(swap::TokenBlockResponse::CurrentArchivingMaxLength(s)) = view {
        return assert_eq!(s.unwrap(), required);
    }
    panic!("Expected CurrentArchiving, got {view:?}");
}
fn assert_token_archive_config_replace(view: swap::TokenBlockResult, required: swap::NextArchiveCanisterConfig) {
    print_backtrace();
    if let swap::TokenBlockResult::Ok(swap::TokenBlockResponse::NextArchiveCanisterConfig(s)) = view {
        return assert_eq!(s, required);
    }
    panic!("Expected NextArchiveCanisterConfig, got {view:?}");
}
fn assert_token_get_blocks(view: archive_token::GetTokenBlocksResult, required: usize) {
    print_backtrace();
    if let archive_token::GetTokenBlocksResult::Ok(s) = view {
        return assert_eq!(s.blocks.len(), required);
    }
    panic!("Expected GetTokenBlocksResult::Ok, got {view:?}");
}

fn assert_swap_block_chain_view(view: &swap::SwapBlockResult, required: swap::BlockChainView) {
    print_backtrace();
    if let swap::SwapBlockResult::Ok(swap::SwapBlockResponse::BlockChain(s)) = view {
        assert_eq!(s.current_archiving, required.current_archiving);
        // assert_eq!(s.latest_block_hash, required.latest_block_hash);
        assert_eq!(s.archive_config, required.archive_config);
        assert_eq!(s.next_block_index, required.next_block_index);
        assert_eq!(s.archived, required.archived);
    } else {
        panic!("Expected BlockChainView, got {view:?}");
    }
}
fn assert_swap_archive_wasm_module(view: swap::SwapBlockResult, required: Vec<u8>) {
    print_backtrace();
    if let swap::SwapBlockResult::Ok(swap::SwapBlockResponse::WasmModule(s)) = view {
        return assert_eq!(s.unwrap(), serde_bytes::ByteBuf::from(required));
    }
    panic!("Expected WasmModule, got {view:?}");
}
fn assert_swap_current_archiving_max_length(view: swap::SwapBlockResult, required: swap::CurrentArchiving) {
    print_backtrace();
    if let swap::SwapBlockResult::Ok(swap::SwapBlockResponse::CurrentArchivingMaxLength(s)) = view {
        return assert_eq!(s.unwrap(), required);
    }
    panic!("Expected CurrentArchiving, got {view:?}");
}
fn assert_swap_archive_config_replace(view: swap::SwapBlockResult, required: swap::NextArchiveCanisterConfig) {
    print_backtrace();
    if let swap::SwapBlockResult::Ok(swap::SwapBlockResponse::NextArchiveCanisterConfig(s)) = view {
        return assert_eq!(s, required);
    }
    panic!("Expected NextArchiveCanisterConfig, got {view:?}");
}
fn assert_swap_get_blocks(view: archive_swap::GetSwapBlocksResult, required: usize) {
    print_backtrace();
    if let archive_swap::GetSwapBlocksResult::Ok(s) = view {
        return assert_eq!(s.blocks.len(), required);
    }
    panic!("Expected GetSwapBlocksResult::Ok, got {view:?}");
}

#[ignore]
#[test]
fn deposit_credit_recovers_after_contention_and_upgrade() {
    use candid::{decode_one, encode_args};
    use std::time::Duration;
    use swap::*;

    let pic = PocketIc::new();
    let owner = Principal::from_text("2ibo7-dia").unwrap();
    let recipient = Principal::from_text("uuc56-gyb").unwrap();
    let token = Principal::from_text("mxzaz-hqaaa-aaaar-qaada-cai").unwrap();
    let ledger = deploy_icrc2(&pic, owner, token, "ckBTC", 8, 10, vec![(owner, 100_000)], recipient);
    let other = Principal::from_text("lvfsa-2aaaa-aaaaq-aaeyq-cai").unwrap();
    let remote = deploy_icrc2(
        &pic,
        owner,
        other,
        "snsICX",
        8,
        100_000,
        vec![(owner, 10_000_000)],
        recipient,
    );
    let id = pic.create_canister_on_subnet(Some(owner), None, pic.get_subnet(token).unwrap());
    assert_ne!(pic.get_subnet(id), pic.get_subnet(other));
    pic.add_cycles(id, INIT_CYCLES);
    pic.install_canister(
        id,
        WASM_MODULE.to_vec(),
        encode_one(None::<InitArgs>).unwrap(),
        Some(owner),
    );
    let swap = PocketedCanisterId::new(id, &pic);
    let service = swap.sender(owner);
    let account = |owner| Account {
        owner,
        subaccount: None,
    };
    let external = |owner| icrc2::Account {
        owner,
        subaccount: None,
    };
    let balance = |owner| ledger.sender(owner).icrc1_balance_of(external(owner)).unwrap();
    let deposit = |to| TokenDepositArgs {
        token,
        from: account(owner),
        to: account(to),
        deposit_amount_without_fee: 1_000u64.into(),
        fee: None,
        created: None,
        memo: None,
    };

    assert!(matches!(
        service.token_deposit(deposit(owner), None).unwrap(),
        TokenChangedResult::Err(BusinessError::TransferFromError(_))
    ));
    assert!(service.token_pending_deposits(0).unwrap().is_empty());
    assert!(swap.sender(recipient).token_pending_deposits(0).is_err());
    assert!(matches!(
        ledger
            .sender(owner)
            .icrc2_approve(icrc2::ApproveArgs::new(external(id), 50_000u64.into()))
            .unwrap(),
        icrc2::Result2::Ok(_)
    ));
    assert!(matches!(
        service.token_deposit(deposit(owner), None).unwrap(),
        TokenChangedResult::Ok(_)
    ));
    assert!(service.token_pending_deposits(0).unwrap().is_empty());

    assert!(matches!(
        remote
            .sender(owner)
            .icrc2_approve(icrc2::ApproveArgs::new(external(id), 5_000_000u64.into()))
            .unwrap(),
        icrc2::Result2::Ok(_)
    ));
    let seed = TokenDepositArgs {
        token: other,
        deposit_amount_without_fee: 2_000_000u64.into(),
        ..deposit(owner)
    };
    assert!(matches!(
        service.token_deposit(seed, None).unwrap(),
        TokenChangedResult::Ok(_)
    ));

    // A cross-subnet withdrawal holds the lock when the local deposit gets its receipt.
    let withdrawal = TokenWithdrawArgs {
        token: other,
        from: account(owner),
        to: account(owner),
        withdraw_amount_without_fee: 100u64.into(),
        fee: None,
        created: None,
        memo: None,
    };
    let submit_withdrawal = || {
        pic.submit_call(
            id,
            owner,
            "token_withdraw",
            encode_args((&withdrawal, None::<u8>)).unwrap(),
        )
        .unwrap()
    };
    let submit_pending = |args: TokenDepositArgs| {
        let debit = submit_withdrawal();
        let credit = pic
            .submit_call(id, owner, "token_deposit", encode_args((args, None::<u8>)).unwrap())
            .unwrap();
        let result = decode_one::<TokenChangedResult>(&pic.await_call(credit).unwrap()).unwrap();
        assert!(
            matches!(&result, TokenChangedResult::Err(BusinessError::SystemError(msg)) if msg.contains("credit pending")),
            "{result:?}"
        );
        decode_one::<TokenChangedResult>(&pic.await_call(debit).unwrap()).unwrap()
    };
    assert!(matches!(submit_pending(deposit(recipient)), TokenChangedResult::Ok(_)));
    let pending = service.token_pending_deposits(0).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].deposit.arg.to, account(recipient));
    assert_eq!(pending[0].deposit.caller, owner);
    assert_eq!(
        swap.sender(recipient).token_balance(token, None).unwrap(),
        Nat::from(0u64)
    );
    let before = balance(id);
    assert_eq!(before, Nat::from(2_000u64));

    pic.upgrade_canister(id, WASM_MODULE.to_vec(), encode_one(None::<()>).unwrap(), Some(owner))
        .unwrap();
    assert_eq!(service.token_pending_deposits(0).unwrap(), pending);
    for seconds in [2, 60] {
        pic.advance_time(Duration::from_secs(seconds));
        for _ in 0..8 {
            pic.tick();
        }
        assert!(service.token_pending_deposits(0).unwrap().is_empty());
        assert_eq!(
            swap.sender(recipient).token_balance(token, None).unwrap(),
            Nat::from(1_000u64)
        );
        assert_eq!(balance(id), before);
    }

    // Fund a non-default source account. The internal recipient must never receive the refund.
    let subaccount = Some(serde_bytes::ByteBuf::from(vec![7; 32]));
    let source = icrc2::Account {
        owner,
        subaccount: subaccount.clone(),
    };
    let transfer = icrc2::TransferArg {
        to: source.clone(),
        amount: 5_000u64.into(),
        fee: None,
        memo: None,
        created_at_time: None,
        from_subaccount: None,
    };
    let reply = pic
        .update_call(token, owner, "icrc1_transfer", encode_one(transfer).unwrap())
        .unwrap();
    assert!(matches!(
        decode_one::<icrc2::Result_>(&reply).unwrap(),
        icrc2::Result_::Ok(_)
    ));
    let approve = icrc2::ApproveArgs {
        from_subaccount: subaccount.clone(),
        ..icrc2::ApproveArgs::new(external(id), 4_000u64.into())
    };
    assert!(matches!(
        ledger.sender(owner).icrc2_approve(approve).unwrap(),
        icrc2::Result2::Ok(_)
    ));
    let slow_ledger = wat::parse_str(include_str!("icrc2/delayed_withdrawal.wat")).unwrap();
    pic.reinstall_canister(other, slow_ledger, vec![], Some(owner)).unwrap();
    let check_delay = |result: TokenChangedResult| {
        assert!(
            matches!(&result, TokenChangedResult::Err(BusinessError::CallCanisterError(message)) if message.contains("delayed withdrawal")),
            "{result:?}"
        );
    };
    let source_balance = || ledger.sender(owner).icrc1_balance_of(source.clone()).unwrap();
    let initial = source_balance();
    let from = Account { owner, subaccount };
    check_delay(submit_pending(TokenDepositArgs {
        from: from.clone(),
        ..deposit(recipient)
    }));
    assert_eq!(source_balance(), initial.clone() - 1_010u64);
    let keep_locked = || {
        for (retry, delay) in [1, 2, 4, 8, 16].into_iter().enumerate() {
            let pending = service.token_pending_deposits(0).unwrap();
            assert_eq!(pending.len(), 1);
            assert!(
                matches!(pending[0].status, DepositStatus::PendingCredit { retries, .. } if retries as usize == retry)
            );
            pic.advance_time(Duration::from_secs(delay));
            let debit = submit_withdrawal();
            check_delay(decode_one::<TokenChangedResult>(&pic.await_call(debit).unwrap()).unwrap());
            for _ in 0..5 {
                pic.tick();
            }
        }
    };
    keep_locked();
    assert!(service.token_pending_deposits(0).unwrap().is_empty());
    assert_eq!(source_balance(), initial.clone() - 20u64);
    assert_eq!(balance(id), before);
    assert_eq!(
        swap.sender(recipient).token_balance(token, None).unwrap(),
        Nat::from(1_000u64)
    );

    // An amount equal to the fee cannot be refunded. Keep it until it can be credited.
    check_delay(submit_pending(TokenDepositArgs {
        from,
        deposit_amount_without_fee: 10u64.into(),
        ..deposit(recipient)
    }));
    keep_locked();
    assert_eq!(service.token_pending_deposits(0).unwrap().len(), 1);
    pic.advance_time(Duration::from_secs(61));
    for _ in 0..8 {
        pic.tick();
    }
    assert!(service.token_pending_deposits(0).unwrap().is_empty());
    assert_eq!(balance(id), before + 10u64);
    assert_eq!(source_balance(), initial - 40u64);
    assert_eq!(
        swap.sender(recipient).token_balance(token, None).unwrap(),
        Nat::from(1_010u64)
    );

    // An undecodable reply is not proof of failure. Neither an uncertain refund nor
    // an uncertain transfer may resume crediting after another timer or upgrade.
    check_delay(submit_pending(deposit(recipient)));
    let missing_receipt = wat::parse_str(
        r#"(module
        (import "ic0" "msg_reply" (func $reply))
        (func (export "canister_update icrc1_transfer") (call $reply))
        (func (export "canister_update icrc2_transfer_from") (call $reply)))"#,
    )
    .unwrap();
    pic.reinstall_canister(token, missing_receipt, vec![], Some(owner))
        .unwrap();
    keep_locked();
    assert!(matches!(
        service.token_deposit(deposit(recipient), None).unwrap(),
        TokenChangedResult::Err(BusinessError::SystemError(message)) if message.contains("ledger outcome unknown")
    ));
    let pending = service.token_pending_deposits(0).unwrap();
    assert_eq!(pending.len(), 2);
    assert!(matches!(pending[0].status, DepositStatus::CheckRefund { .. }));
    assert!(matches!(pending[1].status, DepositStatus::CheckTransfer));
    pic.upgrade_canister(id, WASM_MODULE.to_vec(), encode_one(None::<()>).unwrap(), Some(owner))
        .unwrap();
    pic.advance_time(Duration::from_secs(120));
    for _ in 0..8 {
        pic.tick();
    }
    assert_eq!(service.token_pending_deposits(0).unwrap(), pending);
    assert_eq!(
        swap.sender(recipient).token_balance(token, None).unwrap(),
        Nat::from(1_010u64)
    );
}

#[ignore]
#[test]
fn test_swap_business_apis_fee_refresh() {
    use swap::*;

    let pic = PocketIc::new();
    let admin = Principal::from_text("2ibo7-dia").unwrap();
    let user = Principal::from_text("uuc56-gyb").unwrap();
    let goldao = Principal::from_text("tyyy3-4aaaa-aaaaq-aab7a-cai").unwrap();
    let custom = Principal::from_text("ykio2-paaaa-aaaaj-az5ka-cai").unwrap();
    let id = pic.create_canister_with_settings(Some(admin), None);
    pic.add_cycles(id, INIT_CYCLES);
    pic.install_canister(
        id,
        WASM_MODULE.to_vec(),
        encode_one(None::<InitArgs>).unwrap(),
        Some(admin),
    );
    let swap = PocketedCanisterId::new(id, &pic);
    let service = swap.sender(admin);
    let wallet = swap.sender(user);
    let token = |id| service.token_query(id).unwrap().unwrap();
    let refresh = |id| service.config_token_fee_refresh(id).unwrap();
    let upgrade_ledger_fee = |id, fee: u64| {
        let args = icrc2::LedgerArgument::Upgrade(Some(icrc2::UpgradeArgs {
            transfer_fee: Some(fee.into()),
            change_archive_options: None,
            token_symbol: None,
            metadata: None,
            change_fee_collector: None,
            max_memo_length: None,
            token_name: None,
            feature_flags: None,
        }));
        pic.upgrade_canister(id, ICRC2_WASM_MODULE.to_vec(), encode_one(args).unwrap(), Some(admin))
            .unwrap();
    };

    // The preset must be usable without a refresh. Only a token administrator can refresh it.
    let original = token(goldao);
    assert_eq!(original.decimals, 8);
    assert_eq!(original.fee, 1_000_000_000u64);
    assert!(
        wallet
            .config_token_fee_refresh(goldao)
            .unwrap_err()
            .reject_message
            .contains("BusinessConfigCustomToken")
    );
    assert_eq!(
        refresh(custom),
        TokenChangedResult::Err(BusinessError::NotSupportedToken(custom))
    );

    let ledger = deploy_icrc2(
        &pic,
        admin,
        goldao,
        "GOLDAO",
        8,
        1_000_000_000,
        vec![(user, 50_000_000_000)],
        admin,
    );
    assert_eq!(refresh(goldao), TokenChangedResult::Ok(original.fee.clone()));
    upgrade_ledger_fee(goldao, 1_200_000_000);
    let updated = TokenInfo {
        fee: 1_200_000_000u64.into(),
        ..original.clone()
    };
    assert_eq!(refresh(goldao), TokenChangedResult::Ok(updated.fee.clone()));
    assert_eq!(token(goldao), updated);
    assert!(service.tokens_query().unwrap().contains(&updated));
    assert!(service.config_token_custom_query().unwrap().is_empty());
    assert!(service.config_token_custom_put(updated.clone()).is_err());

    // Custom fees must update the registered token without changing other metadata.
    deploy_icrc2(&pic, admin, custom, "TEST", 8, 100, vec![(user, 10_000)], admin);
    let mut info = TokenInfo {
        canister_id: custom,
        name: "TEST".into(),
        symbol: "TEST".into(),
        decimals: 8,
        is_lp_token: false,
        fee: 100u64.into(),
    };
    service.config_token_custom_put(info.clone()).unwrap();
    upgrade_ledger_fee(custom, 50);
    info.fee = 50u64.into();
    assert_eq!(refresh(custom), TokenChangedResult::Ok(info.fee.clone()));
    assert_eq!(service.config_token_custom_query().unwrap(), vec![info.clone()]);

    pic.upgrade_canister(id, WASM_MODULE.to_vec(), encode_one(None::<()>).unwrap(), Some(admin))
        .unwrap();
    assert_eq!(token(goldao), updated);
    assert_eq!(token(custom), info);

    // Exercise the actual ICRC-2 deposit and ICRC-1 withdrawal with the refreshed fee.
    let account = Account {
        owner: user,
        subaccount: None,
    };
    let external = |owner| icrc2::Account {
        owner,
        subaccount: None,
    };
    let mut deposit = TokenDepositArgs {
        token: goldao,
        from: account.clone(),
        to: account.clone(),
        deposit_amount_without_fee: 6_000_000_000u64.into(),
        fee: Some(original.fee.clone()),
        memo: None,
        created: None,
    };
    assert_eq!(
        wallet.token_deposit(deposit.clone(), None).unwrap(),
        TokenChangedResult::Err(BusinessError::BadTransferFee {
            expected_fee: updated.fee.clone()
        })
    );
    assert!(matches!(
        ledger
            .sender(user)
            .icrc2_approve(icrc2::ApproveArgs::new(external(id), 7_200_000_000u64.into()))
            .unwrap(),
        icrc2::Result2::Ok(_)
    ));
    deposit.fee = None;
    assert!(matches!(
        wallet.token_deposit(deposit, None).unwrap(),
        TokenChangedResult::Ok(_)
    ));
    let withdraw = TokenWithdrawArgs {
        token: goldao,
        from: account.clone(),
        to: account,
        fee: Some(updated.fee),
        withdraw_amount_without_fee: 4_800_000_000u64.into(),
        memo: None,
        created: None,
    };
    assert!(matches!(
        wallet.token_withdraw(withdraw, None).unwrap(),
        TokenChangedResult::Ok(_)
    ));
    assert_eq!(wallet.token_balance(goldao, None).unwrap(), 0u64);
    assert_eq!(ledger.sender(user).icrc1_balance_of(external(id)).unwrap(), 0u64);

    // Restoring the preset removes the override. A zero fee or failed call cannot replace a good fee.
    upgrade_ledger_fee(goldao, 1_000_000_000);
    assert_eq!(refresh(goldao), TokenChangedResult::Ok(original.fee.clone()));
    assert_eq!(token(goldao), original);
    upgrade_ledger_fee(custom, 0);
    assert_eq!(
        refresh(custom),
        TokenChangedResult::Err(BusinessError::InvalidTransferFee {
            token: custom,
            fee: 0u64.into()
        })
    );
    assert_eq!(token(custom), info);
    pic.stop_canister(custom, Some(admin)).unwrap();
    assert!(matches!(
        refresh(custom),
        TokenChangedResult::Err(BusinessError::CallCanisterError(_))
    ));
    assert_eq!(token(custom), info);
}
