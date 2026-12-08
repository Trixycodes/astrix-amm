//! Tests for the Astrix observation ring buffer and `observe` TWAP.

extern crate std;

use super::*;
use crate::tests::{create_sac, setup};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address,
};

struct TwapPool {
    env: Env,
    amm_addr: Address,
    ta_addr: Address,
    tb_addr: Address,
    trader: Address,
}

fn seeded_pool() -> TwapPool {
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

    let trader = Address::generate(&env);
    ta_sac.mint(&trader, &5_000_000);
    tb_sac.mint(&trader, &5_000_000);

    let ta_addr = ta.address.clone();
    let tb_addr = tb.address.clone();
    drop((ta, ta_sac, tb, tb_sac));

    TwapPool {
        env,
        amm_addr,
        ta_addr,
        tb_addr,
        trader,
    }
}

#[test]
fn observe_needs_elapsed_history() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    let observations = amm.get_observations();
    assert_eq!(observations.len(), 1);
    assert_eq!(observations.get(0).unwrap().timestamp, 12_345);

    // No time has passed since the only sample.
    assert!(amm.try_observe(&60).is_err());
    assert!(amm.try_observe(&0).is_err());
}

#[test]
fn observe_averages_a_balanced_pool_near_par() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    p.env.ledger().set_timestamp(12_345 + 100);
    amm.swap(&p.trader, &p.ta_addr, &1_000, &0, &u64::MAX);

    p.env.ledger().set_timestamp(12_345 + 200);
    let quote = amm.observe(&200);

    // 100 s at parity plus 100 s at a barely-moved price.
    assert!(
        (quote.price_a - 1_000_000).abs() < 20_000,
        "expected ~1.0, got {}",
        quote.price_a
    );
    assert_eq!(quote.window_secs, 200);
}

#[test]
fn observe_truncates_to_available_history() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    p.env.ledger().set_timestamp(12_345 + 50);
    amm.swap(&p.trader, &p.ta_addr, &1_000, &0, &u64::MAX);

    p.env.ledger().set_timestamp(12_345 + 60);
    let quote = amm.observe(&1_000_000);
    assert_eq!(
        quote.window_secs, 60,
        "asked for far more history than exists, so the window is the real span"
    );
}

#[test]
fn twap_is_more_stable_than_spot_after_a_large_swap() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    p.env.ledger().set_timestamp(12_345 + 100);
    amm.swap(&p.trader, &p.ta_addr, &500_000, &0, &u64::MAX);

    p.env.ledger().set_timestamp(12_345 + 200);
    let quote = amm.observe(&200);
    let (spot_a, _) = amm.price_ratio();

    assert!(
        (quote.price_a - spot_a).abs() > 10_000,
        "a 100 s window that predates the swap must not collapse to spot"
    );
    assert!(quote.price_a > spot_a, "spot fell after selling token A");
}

#[test]
fn ring_buffer_keeps_one_sample_per_ledger() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let provider = Address::generate(&p.env);
    let ta = soroban_sdk::token::StellarAssetClient::new(&p.env, &p.ta_addr);
    let tb = soroban_sdk::token::StellarAssetClient::new(&p.env, &p.tb_addr);
    ta.mint(&provider, &100_000);
    tb.mint(&provider, &100_000);

    // Two deposits in the same ledger must not add a second sample.
    amm.add_liquidity(&provider, &10_000, &10_000, &0, &u64::MAX);
    amm.add_liquidity(&provider, &10_000, &10_000, &0, &u64::MAX);
    assert_eq!(amm.get_observations().len(), 1);

    p.env.ledger().set_timestamp(12_345 + 10);
    amm.add_liquidity(&provider, &10_000, &10_000, &0, &u64::MAX);
    assert_eq!(amm.get_observations().len(), 2);
}
