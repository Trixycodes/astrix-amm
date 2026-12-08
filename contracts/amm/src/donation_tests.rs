//! Tests for `donate`: share-less liquidity that accrues to existing LPs.

extern crate std;

use super::*;
use crate::tests::{create_sac, setup};
use soroban_sdk::{testutils::Address as _, token::TokenClient as StellarTokenClient, Address};

struct DonationPool {
    env: Env,
    amm_addr: Address,
    ta_addr: Address,
    tb_addr: Address,
    provider: Address,
    donor: Address,
}

fn seeded_pool() -> DonationPool {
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
        &0_i128,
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

    let donor = Address::generate(&env);
    ta_sac.mint(&donor, &100_000);
    tb_sac.mint(&donor, &100_000);

    let ta_addr = ta.address.clone();
    let tb_addr = tb.address.clone();
    drop((ta, ta_sac, tb, tb_sac));

    DonationPool {
        env,
        amm_addr,
        ta_addr,
        tb_addr,
        provider,
        donor,
    }
}

#[test]
fn donate_deepens_reserves_without_minting_shares() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let before = amm.get_info();

    let (reserve_a, reserve_b) = amm.donate(&p.donor, &5_000, &7_000);

    let after = amm.get_info();
    assert_eq!(reserve_a, before.reserve_a + 5_000);
    assert_eq!(reserve_b, before.reserve_b + 7_000);
    assert_eq!(after.reserve_a, reserve_a);
    assert_eq!(after.reserve_b, reserve_b);
    assert_eq!(after.total_shares, before.total_shares);
    assert_eq!(amm.shares_of(&p.donor), 0);
}

#[test]
fn donation_increases_lp_payout() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let shares = amm.shares_of(&p.provider);

    let before = amm.get_info();
    let expected_before = shares * before.reserve_a / before.total_shares;

    amm.donate(&p.donor, &50_000, &0);

    let after = amm.get_info();
    let expected_after = shares * after.reserve_a / after.total_shares;
    assert!(
        expected_after > expected_before,
        "donation should raise the per-share redemption value"
    );

    let ta = StellarTokenClient::new(&p.env, &p.ta_addr);
    let balance_before = ta.balance(&p.provider);
    amm.remove_liquidity(&p.provider, &shares, &0, &0, &u64::MAX);
    assert_eq!(
        ta.balance(&p.provider) - balance_before,
        expected_after,
        "LP should receive the donated value pro rata"
    );
}

#[test]
fn donate_rejects_zero_negative_and_paused() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    assert!(amm.try_donate(&p.donor, &0, &0).is_err());
    assert!(amm.try_donate(&p.donor, &-1, &10).is_err());

    amm.pause();
    assert!(amm.try_donate(&p.donor, &1_000, &0).is_err());
}

#[test]
fn donate_accepts_a_single_token() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let before = amm.get_info();

    let (reserve_a, reserve_b) = amm.donate(&p.donor, &0, &2_500);
    assert_eq!(reserve_a, before.reserve_a);
    assert_eq!(reserve_b, before.reserve_b + 2_500);
    assert_eq!(
        StellarTokenClient::new(&p.env, &p.tb_addr).balance(&p.amm_addr),
        reserve_b
    );
}
