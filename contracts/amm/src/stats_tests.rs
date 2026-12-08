//! Tests for the Astrix lifetime pool-activity counters (`get_stats`).

extern crate std;

use super::*;
use crate::tests::{create_sac, setup};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address,
};

struct StatsPool {
    env: Env,
    amm_addr: Address,
    ta_addr: Address,
    tb_addr: Address,
    trader: Address,
}

fn seeded_pool() -> StatsPool {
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
    ta_sac.mint(&trader, &1_000_000);
    tb_sac.mint(&trader, &1_000_000);

    let ta_addr = ta.address.clone();
    let tb_addr = tb.address.clone();
    drop((ta, ta_sac, tb, tb_sac));

    StatsPool {
        env,
        amm_addr,
        ta_addr,
        tb_addr,
        trader,
    }
}

#[test]
fn stats_start_at_zero() {
    let p = seeded_pool();
    let stats = AmmPoolClient::new(&p.env, &p.amm_addr).get_stats();
    assert_eq!(stats.total_swaps, 0);
    assert_eq!(stats.volume_a, 0);
    assert_eq!(stats.volume_b, 0);
    assert_eq!(stats.fees_a, 0);
    assert_eq!(stats.fees_b, 0);
    assert_eq!(stats.last_swap_at, 0);
}

#[test]
fn swap_records_volume_fees_and_timestamp() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    p.env.ledger().set_timestamp(50_000);
    amm.swap(&p.trader, &p.ta_addr, &10_000, &0, &u64::MAX);

    let stats = amm.get_stats();
    assert_eq!(stats.total_swaps, 1);
    assert_eq!(stats.volume_a, 10_000);
    // 30 bps of 10_000 = 30.
    assert_eq!(stats.fees_a, 30);
    assert_eq!(stats.volume_b, 0);
    assert_eq!(stats.fees_b, 0);
    assert_eq!(stats.last_swap_at, 50_000);

    p.env.ledger().set_timestamp(60_000);
    amm.swap(&p.trader, &p.tb_addr, &20_000, &0, &u64::MAX);

    let stats = amm.get_stats();
    assert_eq!(stats.total_swaps, 2);
    assert_eq!(stats.volume_a, 10_000);
    assert_eq!(stats.volume_b, 20_000);
    assert_eq!(stats.fees_a, 30);
    assert_eq!(stats.fees_b, 60);
    assert_eq!(stats.last_swap_at, 60_000);
}

#[test]
fn failed_swap_does_not_move_counters() {
    let p = seeded_pool();
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    // min_out far above any achievable output -> SlippageExceeded.
    let result = amm.try_swap(&p.trader, &p.ta_addr, &10_000, &i128::MAX, &u64::MAX);
    assert!(result.is_err());

    let stats = amm.get_stats();
    assert_eq!(stats.total_swaps, 0);
    assert_eq!(stats.volume_a, 0);
    assert_eq!(stats.fees_a, 0);
}
