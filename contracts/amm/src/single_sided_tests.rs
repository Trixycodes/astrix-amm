//! Tests for `add_liquidity_single`: one-token deposits with an internal swap.

extern crate std;

use super::*;
use crate::tests::{assert_reserves_match_balances, create_sac, setup};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::TokenClient as StellarTokenClient,
    Address,
};

fn seed(protocol_fee_bps: i128) -> (Env, Address, Address, Address, Address, Address) {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, ta_sac) = create_sac(&env, &admin);
    let (tb, tb_sac) = create_sac(&env, &admin);

    AmmPoolClient::new(&env, &amm_addr).initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &30_i128,
        &admin,
        &protocol_fee_bps,
    );

    let provider = Address::generate(&env);
    ta_sac.mint(&provider, &10_000_000);
    tb_sac.mint(&provider, &10_000_000);
    AmmPoolClient::new(&env, &amm_addr).add_liquidity(
        &provider,
        &1_000_000,
        &1_000_000,
        &0,
        &u64::MAX,
    );

    let depositor = Address::generate(&env);
    // The depositor only ever holds token A.
    ta_sac.mint(&depositor, &1_000_000);

    let ta_addr = ta.address.clone();
    let tb_addr = tb.address.clone();
    drop((ta, ta_sac, tb, tb_sac));
    (env, amm_addr, ta_addr, tb_addr, provider, depositor)
}

#[test]
fn single_sided_deposit_mints_shares_from_one_token() {
    let (env, amm_addr, ta_addr, _tb_addr, _provider, depositor) = seed(0);
    let amm = AmmPoolClient::new(&env, &amm_addr);

    let shares = amm.add_liquidity_single(&depositor, &ta_addr, &100_000, &0, &u64::MAX);
    assert!(shares > 0);

    assert_eq!(amm.shares_of(&depositor), shares);
    assert_eq!(
        StellarTokenClient::new(&env, &ta_addr).balance(&depositor),
        900_000,
        "the full amount_in is pulled and only unused tokens are refunded"
    );
    assert_reserves_match_balances(&amm, &env);
}

#[test]
fn single_sided_deposit_keeps_accounting_with_protocol_fee() {
    let (env, amm_addr, ta_addr, _tb_addr, _provider, depositor) = seed(10);
    let amm = AmmPoolClient::new(&env, &amm_addr);

    amm.add_liquidity_single(&depositor, &ta_addr, &250_000, &0, &u64::MAX);
    let (accrued_a, _accrued_b) = amm.get_accrued_fees();
    assert!(accrued_a > 0, "internal swap must charge the protocol fee");
    assert_reserves_match_balances(&amm, &env);
}

#[test]
fn single_sided_deposit_is_removable() {
    let (env, amm_addr, ta_addr, tb_addr, _provider, depositor) = seed(0);
    let amm = AmmPoolClient::new(&env, &amm_addr);

    let tb = StellarTokenClient::new(&env, &tb_addr);
    assert_eq!(
        tb.balance(&depositor),
        0,
        "the depositor starts with no token B"
    );

    let shares = amm.add_liquidity_single(&depositor, &ta_addr, &100_000, &0, &u64::MAX);
    let b_before = tb.balance(&depositor);

    let (out_a, out_b) = amm.remove_liquidity(&depositor, &shares, &0, &0, &u64::MAX);
    assert!(out_a > 0 && out_b > 0);
    assert_eq!(
        tb.balance(&depositor),
        b_before + out_b,
        "the withdrawal pays out token B that was never held up front"
    );
    assert_reserves_match_balances(&amm, &env);
}

#[test]
fn single_sided_deposit_enforces_slippage_and_pause() {
    let (env, amm_addr, ta_addr, _tb_addr, _provider, depositor) = seed(0);
    let amm = AmmPoolClient::new(&env, &amm_addr);

    let before = amm.get_info();
    assert!(amm
        .try_add_liquidity_single(&depositor, &ta_addr, &100_000, &i128::MAX, &u64::MAX)
        .is_err());
    let after = amm.get_info();
    assert_eq!(before.total_shares, after.total_shares);

    amm.pause();
    assert!(amm
        .try_add_liquidity_single(&depositor, &ta_addr, &100_000, &0, &u64::MAX)
        .is_err());
}

#[test]
fn single_sided_deposit_requires_a_seeded_pool_and_known_token() {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, _ta_sac) = create_sac(&env, &admin);
    let (tb, _tb_sac) = create_sac(&env, &admin);
    AmmPoolClient::new(&env, &amm_addr).initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &30_i128,
        &admin,
        &0_i128,
    );
    let amm = AmmPoolClient::new(&env, &amm_addr);
    let depositor = Address::generate(&env);

    assert!(amm
        .try_add_liquidity_single(&depositor, &ta.address, &100_000, &0, &u64::MAX)
        .is_err());

    // Expired deadline is rejected before any token movement.
    env.ledger().set_timestamp(1_000);
    assert!(amm
        .try_add_liquidity_single(&depositor, &ta.address, &100_000, &0, &999)
        .is_err());
}
