use super::*;
use near_sdk::state_init::StateInitV1;
use near_sdk::test_utils::{get_logs, VMContextBuilder};
use near_sdk::testing_env;
use near_sdk::universal_state_init::UniversalStateInitV1;

const SPONSOR: &str = "helper.trezu.near";
const OWNER: &str = "trezu.near";
const ED25519_KEY: &str = "ed25519:4fJLrgA11h1136q8ERGbQGfB7dQr7AC3vSDMy115nU5q";

fn wallet_code() -> GlobalContractId {
    GlobalContractId::AccountId("eip712-wallet-contract.trezu.near".parse().unwrap())
}

fn other_code() -> GlobalContractId {
    GlobalContractId::AccountId("someone-else.near".parse().unwrap())
}

/// Context of a call made through the sponsor's own (function-call) key.
fn context(block_timestamp_ns: u64) -> VMContextBuilder {
    let mut ctx = VMContextBuilder::new();
    ctx.current_account_id(SPONSOR.parse().unwrap())
        .predecessor_account_id(SPONSOR.parse().unwrap())
        .signer_account_id(SPONSOR.parse().unwrap())
        .block_timestamp(block_timestamp_ns);
    ctx
}

fn setup(max_accounts_per_window: u32) -> Contract {
    setup_limits(max_accounts_per_window, 100)
}

fn setup_limits(max_accounts_per_window: u32, max_relays_per_window: u32) -> Contract {
    testing_env!(context(1_000).build());
    Contract::new(
        OWNER.parse().unwrap(),
        "near".parse().unwrap(),
        vec![wallet_code()],
        U64(60),
        max_accounts_per_window,
        max_relays_per_window,
    )
}

fn key() -> PublicKey {
    ED25519_KEY.parse().unwrap()
}

// ─── Named ──────────────────────────────────────────────────────────────────

#[test]
fn named_account_under_registrar() {
    let mut c = setup(10);
    let _ = c.create_named_account("alice.near".parse().unwrap(), key());
    assert_eq!(
        get_logs(),
        vec![
            r#"EVENT_JSON:{"standard":"account_sponsor","version":"1.0.0","event":"account_requested","data":[{"kind":"named","account_id":"alice.near"}]}"#
        ]
    );
}

#[test]
#[should_panic(expected = "Only direct sub-accounts of near can be created")]
fn named_account_must_be_direct_child_of_registrar() {
    let mut c = setup(10);
    let _ = c.create_named_account("team.alice.near".parse().unwrap(), key());
}

#[test]
#[should_panic(expected = "Only direct sub-accounts of near can be created")]
fn named_account_other_top_level_refused() {
    let mut c = setup(10);
    let _ = c.create_named_account("alice.tg".parse().unwrap(), key());
}

// ─── Implicit ───────────────────────────────────────────────────────────────

#[test]
fn implicit_accounts_accepted() {
    let mut c = setup(10);
    let _ = c.create_implicit_account("11".repeat(32).parse().unwrap(), None);
    let _ = c.create_implicit_account(format!("0x{}", "ab".repeat(20)).parse().unwrap(), None);
}

#[test]
#[should_panic(expected = "Expected a NEAR-implicit")]
fn implicit_refuses_named() {
    let mut c = setup(10);
    let _ = c.create_implicit_account("alice.near".parse().unwrap(), None);
}

#[test]
#[should_panic(expected = "Expected a NEAR-implicit")]
fn implicit_refuses_deterministic() {
    let mut c = setup(10);
    let _ = c.create_implicit_account(format!("0s{}", "ab".repeat(20)).parse().unwrap(), None);
}

// ─── Deterministic (NEP-616) ────────────────────────────────────────────────

#[test]
fn deterministic_with_allowed_code() {
    let mut c = setup(10);
    let state_init =
        StateInit::V1(StateInitV1::code(wallet_code()).with_data_entry(vec![], vec![1, 2, 3]));
    let expected = state_init.derive_account_id();
    assert!(expected.as_str().starts_with("0s"));
    let _ = c.create_deterministic_account(state_init);
    assert!(get_logs()[0].contains(&format!(r#""account_id":"{expected}""#)));
}

#[test]
#[should_panic(expected = "not on the sponsor's allowlist")]
fn deterministic_refuses_unknown_code() {
    let mut c = setup(10);
    let _ = c.create_deterministic_account(StateInit::V1(StateInitV1::code(other_code())));
}

// ─── Universal (NEP-655) ────────────────────────────────────────────────────

fn universal(v1: UniversalStateInitV1) -> RawStateInit {
    UniversalStateInit::V1(v1).to_raw()
}

/// NEAR Signer's quantum-safe account 1 of the public BIP-39 test phrase
/// (NEP-649, `m/44'/397'/0'/0'/1'`). Handle, state init and `0u` id computed
/// independently (Python hashlib, and near-signer's `borsh.mjs`).
const ML_DSA_65_KEY: &str = "ml-dsa-65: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";
const ML_DSA_65_HANDLE: &str = "ml-dsa-65-hash:9JyMs3goGhjU99PmkpbPrz4Y9hDLrZ5mVEcYpQjjSXT1";
const ML_DSA_65_STATE_INIT: &str = "AAAAAAAAAQAAAAN7eBhkri+H1eOQz+8P/W+D6Jo5q1lVj0v3VTfAB4yNJA==";
const ML_DSA_65_ACCOUNT: &str = "0u93dqa2195458tvcqrytek0769bzh748ky9ej02ctp52zm628c8wg";

fn ml_dsa_65_handle() -> PublicKeyHandle {
    ML_DSA_65_HANDLE.parse().unwrap()
}

fn ml_dsa_65_state_init() -> RawStateInit {
    serde_json::from_value(serde_json::json!(ML_DSA_65_STATE_INIT)).unwrap()
}

#[test]
fn ml_dsa_65_account_matches_the_formula() {
    let c = setup(10);
    for key in [ML_DSA_65_KEY, ML_DSA_65_HANDLE] {
        let account = c.ml_dsa_65_account(key.to_string());
        assert_eq!(account.account_id.as_str(), ML_DSA_65_ACCOUNT);
        assert_eq!(account.access_key.to_string(), ML_DSA_65_HANDLE);
        assert_eq!(account.state_init, ml_dsa_65_state_init());
    }
    // 00 | 00 | 00000000 | 01000000 | 03 | handle
    let raw = ml_dsa_65_state_init().0;
    assert_eq!(raw.len(), 43);
    assert_eq!(&raw[..11], &[0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 3]);
    assert_eq!(&raw[11..], ml_dsa_65_handle().key_data());
    assert_eq!(
        universal(UniversalStateInitV1::default().with_access_key(ml_dsa_65_handle())),
        ml_dsa_65_state_init()
    );
}

#[test]
#[should_panic(expected = "Expected an ml-dsa-65 public key or ml-dsa-65-hash handle")]
fn ml_dsa_65_account_refuses_other_keys() {
    let c = setup(10);
    let _ = c.ml_dsa_65_account(ED25519_KEY.to_string());
}

#[test]
#[should_panic(expected = "Invalid ml-dsa-65 public key")]
fn ml_dsa_65_account_refuses_a_truncated_key() {
    let c = setup(10);
    let _ = c.ml_dsa_65_account(ML_DSA_65_KEY[..ML_DSA_65_KEY.len() - 4].to_string());
}

#[test]
fn universal_ml_dsa_65_implicit() {
    let mut c = setup(10);
    let _ = c.create_universal_account(ml_dsa_65_state_init());
    assert_eq!(
        get_logs(),
        vec![format!(
            r#"EVENT_JSON:{{"standard":"account_sponsor","version":"1.0.0","event":"account_requested","data":[{{"kind":"universal","account_id":"{ML_DSA_65_ACCOUNT}"}}]}}"#
        )]
    );
}

#[test]
#[should_panic(expected = "must be an ML-DSA-65 implicit account")]
fn universal_refuses_ed25519_key_only() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default().with_access_key(key()),
    ));
}

#[test]
#[should_panic(expected = "must be an ML-DSA-65 implicit account")]
fn universal_refuses_ml_dsa_65_with_data() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default()
            .with_access_key(ml_dsa_65_handle())
            .with_data_entry(b"k".to_vec(), b"v".to_vec()),
    ));
}

#[test]
#[should_panic(expected = "must be an ML-DSA-65 implicit account")]
fn universal_refuses_two_ml_dsa_65_keys() {
    let other: PublicKeyHandle = "ml-dsa-65-hash:11111111111111111111111111111111"
        .parse()
        .unwrap();
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default()
            .with_access_key(ml_dsa_65_handle())
            .with_access_key(other),
    ));
}

#[test]
#[should_panic(expected = "must be an ML-DSA-65 implicit account")]
fn universal_refuses_ml_dsa_65_with_another_key() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default()
            .with_access_key(ml_dsa_65_handle())
            .with_access_key(key()),
    ));
}

#[test]
fn universal_with_allowed_code() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default().with_code(wallet_code()),
    ));
}

#[test]
#[should_panic(expected = "not on the sponsor's allowlist")]
fn universal_refuses_unknown_code() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(
        UniversalStateInitV1::default()
            .with_code(other_code())
            .with_access_key(key()),
    ));
}

#[test]
#[should_panic(expected = "must be an ML-DSA-65 implicit account")]
fn universal_refuses_uncontrollable_account() {
    let mut c = setup(10);
    let _ = c.create_universal_account(universal(UniversalStateInitV1::default()));
}

#[test]
#[should_panic(expected = "Invalid universal state init")]
fn universal_refuses_trailing_bytes() {
    let mut c = setup(10);
    let mut raw = ml_dsa_65_state_init();
    raw.0.push(0);
    let _ = c.create_universal_account(raw);
}

// ─── Rate limit ─────────────────────────────────────────────────────────────

#[test]
#[should_panic(expected = "Too many accounts created recently")]
fn rate_limit_applies_across_kinds() {
    let mut c = setup(2);
    let _ = c.create_implicit_account("11".repeat(32).parse().unwrap(), None);
    let _ = c.create_named_account("alice.near".parse().unwrap(), key());
    let _ = c.create_implicit_account("22".repeat(32).parse().unwrap(), None);
}

#[test]
fn rate_limit_resets_after_window() {
    let mut c = setup(1);
    let _ = c.create_implicit_account("11".repeat(32).parse().unwrap(), None);
    assert_eq!(c.get_config().remaining_accounts_in_window, 0);

    testing_env!(context(1_000 + 60 * 1_000_000_000).build());
    assert_eq!(c.get_config().remaining_accounts_in_window, 1);
    let _ = c.create_implicit_account("22".repeat(32).parse().unwrap(), None);
    assert_eq!(c.get_config().remaining_accounts_in_window, 0);
}

// ─── Admin ──────────────────────────────────────────────────────────────────

fn as_owner(deposit_yocto: u128) {
    let mut ctx = context(1_000);
    ctx.predecessor_account_id(OWNER.parse().unwrap())
        .attached_deposit(NearToken::from_yoctonear(deposit_yocto));
    testing_env!(ctx.build());
}

#[test]
fn owner_manages_allowlist_and_limits() {
    let mut c = setup(10);
    as_owner(1);
    c.add_allowed_code(other_code());
    c.add_allowed_code(other_code());
    c.set_rate_limits(U64(3600), 5, 7);
    let config = c.get_config();
    assert_eq!(config.allowed_codes, vec![wallet_code(), other_code()]);
    assert_eq!(
        (config.max_accounts_per_window, config.window_secs.0),
        (5, 3600)
    );

    c.remove_allowed_code(wallet_code());
    assert_eq!(c.get_config().allowed_codes, vec![other_code()]);
}

#[test]
#[should_panic(expected = "Requires attached deposit of exactly 1 yoctoNEAR")]
fn admin_needs_one_yocto() {
    let mut c = setup(10);
    as_owner(0);
    c.add_allowed_code(other_code());
}

/// The sponsor's own key calls with the sponsor as predecessor, and a
/// function-call key cannot attach a deposit: it must not pass as owner even
/// if the sponsor account were the owner.
#[test]
#[should_panic(expected = "Requires attached deposit of exactly 1 yoctoNEAR")]
fn public_key_cannot_administer() {
    testing_env!(context(1_000).build());
    let mut c = Contract::new(
        SPONSOR.parse().unwrap(),
        "near".parse().unwrap(),
        vec![],
        U64(60),
        10,
        10,
    );
    c.set_rate_limits(U64(1), u32::MAX, u32::MAX);
}

#[test]
#[should_panic(expected = "Only the owner can do this")]
fn non_owner_cannot_administer() {
    let mut c = setup(10);
    let mut ctx = context(1_000);
    ctx.predecessor_account_id("mallory.near".parse().unwrap())
        .attached_deposit(NearToken::from_yoctonear(1));
    testing_env!(ctx.build());
    c.propose_owner("mallory.near".parse().unwrap());
}

// ─── Relay ──────────────────────────────────────────────────────────────────

fn wallet_state_init() -> StateInit {
    StateInit::V1(StateInitV1::code(wallet_code()).with_data_entry(vec![], vec![7]))
}

/// `{"msg": …, "proof": …}` with a number serde_json::Value would rewrite
/// (beyond u64) and key order a re-encoding could change: must arrive as is.
const RELAY_ARGS: &str =
    r#"{"proof":"p","msg":{"nonce":340282366920938463463374607431768211455,"z":1,"a":2}}"#;

fn relay_args() -> Base64VecU8 {
    Base64VecU8(RELAY_ARGS.as_bytes().to_vec())
}

#[test]
fn relay_deterministic_wallet() {
    let mut c = setup(10);
    let state_init = wallet_state_init();
    let wallet = state_init.derive_account_id();
    let _ = c.relay_execute_signed(WalletStateInit::Deterministic(state_init), relay_args());
    let logs = get_logs();
    assert!(logs[0].contains(r#""event":"relay_requested""#));
    assert!(logs[0].contains(&format!(r#""account_id":"{wallet}""#)));
    let config = c.get_config();
    assert_eq!(config.remaining_relays_in_window, 99);
    // Relays don't use up the account-creation budget.
    assert_eq!(config.remaining_accounts_in_window, 10);
}

#[test]
fn relay_forwards_args_byte_for_byte() {
    let mut c = setup(10);
    let _ = c.relay_execute_signed(
        WalletStateInit::Deterministic(wallet_state_init()),
        relay_args(),
    );
    let receipts = near_sdk::test_utils::get_created_receipts();
    let call = receipts
        .iter()
        .flat_map(|r| r.actions.iter())
        .find_map(|a| match a {
            near_sdk::mock::MockAction::FunctionCallWeight {
                method_name,
                args,
                attached_deposit,
                ..
            } => Some((method_name.clone(), args.clone(), *attached_deposit)),
            _ => None,
        })
        .expect("w_execute_signed call");
    assert_eq!(call.0, b"w_execute_signed".to_vec());
    assert_eq!(call.1, RELAY_ARGS.as_bytes().to_vec());
    assert_eq!(call.2, NearToken::from_yoctonear(1));
}

#[test]
fn relay_universal_wallet() {
    let mut c = setup(10);
    let raw =
        UniversalStateInit::V1(UniversalStateInitV1::default().with_code(wallet_code())).to_raw();
    let wallet = raw.try_derive_account_id().unwrap();
    let _ = c.relay_execute_signed(WalletStateInit::Universal(raw), relay_args());
    assert!(get_logs()[0].contains(&format!(r#""account_id":"{wallet}""#)));
}

#[test]
#[should_panic(expected = "not on the sponsor's allowlist")]
fn relay_refuses_unallowlisted_deterministic_code() {
    let mut c = setup(10);
    let state_init = StateInit::V1(StateInitV1::code(other_code()));
    let _ = c.relay_execute_signed(WalletStateInit::Deterministic(state_init), relay_args());
}

#[test]
#[should_panic(expected = "not on the sponsor's allowlist")]
fn relay_refuses_unallowlisted_universal_code() {
    let mut c = setup(10);
    let raw =
        UniversalStateInit::V1(UniversalStateInitV1::default().with_code(other_code())).to_raw();
    let _ = c.relay_execute_signed(WalletStateInit::Universal(raw), relay_args());
}

#[test]
#[should_panic(expected = "needs contract code")]
fn relay_refuses_key_only_universal_init() {
    let mut c = setup(10);
    let _ = c.relay_execute_signed(
        WalletStateInit::Universal(ml_dsa_65_state_init()),
        relay_args(),
    );
}

#[test]
#[should_panic(expected = "Too many relays recently")]
fn relay_rate_limit() {
    let mut c = setup_limits(10, 1);
    let _ = c.relay_execute_signed(
        WalletStateInit::Deterministic(wallet_state_init()),
        relay_args(),
    );
    let _ = c.relay_execute_signed(
        WalletStateInit::Deterministic(wallet_state_init()),
        relay_args(),
    );
}

#[test]
fn wallet_state_init_json_shape() {
    let json = serde_json::json!({ "deterministic": wallet_state_init() });
    let parsed: WalletStateInit = serde_json::from_value(json).unwrap();
    assert!(matches!(parsed, WalletStateInit::Deterministic(_)));
    let parsed: WalletStateInit =
        serde_json::from_value(serde_json::json!({ "universal": "AA==" })).unwrap();
    assert!(matches!(parsed, WalletStateInit::Universal(_)));
}

// ─── Callers ────────────────────────────────────────────────────────────────

fn as_outsider() {
    let mut ctx = context(1_000);
    ctx.predecessor_account_id("dapp.near".parse().unwrap());
    testing_env!(ctx.build());
}

#[test]
#[should_panic(expected = "Only callable with the sponsor account's own access keys")]
fn outsider_cannot_create_accounts() {
    let mut c = setup(10);
    as_outsider();
    let _ = c.create_implicit_account("11".repeat(32).parse().unwrap(), None);
}

#[test]
#[should_panic(expected = "Only callable with the sponsor account's own access keys")]
fn outsider_cannot_relay() {
    let mut c = setup(10);
    as_outsider();
    let _ = c.relay_execute_signed(
        WalletStateInit::Deterministic(wallet_state_init()),
        relay_args(),
    );
}

// ─── Ownership ──────────────────────────────────────────────────────────────

#[test]
fn ownership_moves_in_two_steps() {
    let mut c = setup(10);
    as_owner(1);
    c.propose_owner("ops.near".parse().unwrap());
    assert_eq!(c.get_config().owner_id.as_str(), OWNER);
    assert_eq!(
        c.get_config().pending_owner_id.unwrap().as_str(),
        "ops.near"
    );

    let mut ctx = context(1_000);
    ctx.predecessor_account_id("ops.near".parse().unwrap())
        .attached_deposit(NearToken::from_yoctonear(1));
    testing_env!(ctx.build());
    c.accept_owner();
    let config = c.get_config();
    assert_eq!(config.owner_id.as_str(), "ops.near");
    assert!(config.pending_owner_id.is_none());
}

#[test]
#[should_panic(expected = "Only the proposed owner can accept")]
fn only_proposed_owner_accepts() {
    let mut c = setup(10);
    as_owner(1);
    c.propose_owner("ops.near".parse().unwrap());
    let mut ctx = context(1_000);
    ctx.predecessor_account_id("mallory.near".parse().unwrap())
        .attached_deposit(NearToken::from_yoctonear(1));
    testing_env!(ctx.build());
    c.accept_owner();
}

#[test]
fn admin_changes_are_logged() {
    let mut c = setup(10);
    as_owner(1);
    c.add_allowed_code(other_code());
    c.set_rate_limits(U64(10), 1, 2);
    let logs = get_logs();
    assert!(
        logs[0].contains(r#""event":"allowed_code_added""#),
        "{logs:?}"
    );
    assert!(logs[1].contains(r#""event":"rate_limits_set""#), "{logs:?}");
}

// ─── ML-DSA-65 implicit accounts through create_implicit_account ────────────

#[test]
fn implicit_ml_dsa_65_account_with_its_key() {
    for key in [ML_DSA_65_KEY, ML_DSA_65_HANDLE] {
        let mut c = setup(10);
        let _ =
            c.create_implicit_account(ML_DSA_65_ACCOUNT.parse().unwrap(), Some(key.to_string()));
        assert_eq!(
            get_logs(),
            vec![format!(
                r#"EVENT_JSON:{{"standard":"account_sponsor","version":"1.0.0","event":"account_requested","data":[{{"kind":"universal","account_id":"{ML_DSA_65_ACCOUNT}"}}]}}"#
            )]
        );
    }
}

#[test]
#[should_panic(expected = "is not the ML-DSA-65 implicit account of this key")]
fn implicit_ml_dsa_65_account_must_match_the_key() {
    let mut c = setup(10);
    let other = c.ml_dsa_65_account("ml-dsa-65-hash:11111111111111111111111111111111".to_string());
    let _ = c.create_implicit_account(other.account_id, Some(ML_DSA_65_HANDLE.to_string()));
}

#[test]
#[should_panic(expected = "is not the ML-DSA-65 implicit account of this key")]
fn implicit_key_cannot_turn_a_hex_id_into_another_account() {
    let mut c = setup(10);
    let _ = c.create_implicit_account(
        "11".repeat(32).parse().unwrap(),
        Some(ML_DSA_65_HANDLE.to_string()),
    );
}

#[test]
#[should_panic(expected = "Expected an ml-dsa-65 public key or ml-dsa-65-hash handle")]
fn implicit_public_key_must_be_ml_dsa_65() {
    let mut c = setup(10);
    let _ = c.create_implicit_account(
        "11".repeat(32).parse().unwrap(),
        Some(ED25519_KEY.to_string()),
    );
}

#[test]
#[should_panic(expected = "needs its public_key")]
fn implicit_0u_account_needs_its_key() {
    let mut c = setup(10);
    let _ = c.create_implicit_account(ML_DSA_65_ACCOUNT.parse().unwrap(), None);
}

#[test]
#[should_panic(expected = "Too many accounts created recently")]
fn implicit_ml_dsa_65_counts_against_the_rate_limit() {
    let mut c = setup(1);
    let _ = c.create_implicit_account("11".repeat(32).parse().unwrap(), None);
    let _ = c.create_implicit_account(
        ML_DSA_65_ACCOUNT.parse().unwrap(),
        Some(ML_DSA_65_HANDLE.to_string()),
    );
}
