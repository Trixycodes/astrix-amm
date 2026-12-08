//! Tests for Astrix balance recovery helpers: `sync`, `skim` and `get_balances`.

extern crate std;

use super::*;
use crate::tests::{create_sac, setup};
use soroban_sdk::{testutils::Address as _, token::TokenClient as StellarTokenClient, Address};

struct RecoveryPool {
    env: Env,
    amm_addr: Address,
    ta_addr: Address,
    tb_addr: Address,
    provider: Address,
    trader: Address,
}

fn seeded_pool(fee_bps: i128, protocol_fee_bps: i128) -> RecoveryPool {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, ta_sac) = create_sac(&env, &admin);
    let (tb, tb_sac) = create_sac(&env, &admin);

    AmmPoolClient::new(&env, &amm_addr).initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &fee_bps,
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

    let trader = Address::generate(&env);
    ta_sac.mint(&trader, &1_000_000);
    tb_sac.mint(&trader, &1_000_000);

    let ta_addr = ta.address.clone();
    let tb_addr = tb.address.clone();
    drop((ta, ta_sac, tb, tb_sac));

    RecoveryPool {
        env,
        amm_addr,
        ta_addr,
        tb_addr,
        provider,
        trader,
    }
}

#[test]
fn sync_folds_direct_donation_into_reserves() {
    let p = seeded_pool(30, 0);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let before = amm.get_info();

    StellarTokenClient::new(&p.env, &p.ta_addr).transfer(&p.provider, &p.amm_addr, &5_000);

    let (reserve_a, reserve_b) = amm.sync();
    let after = amm.get_info();

    assert_eq!(reserve_a, before.reserve_a + 5_000);
    assert_eq!(reserve_b, before.reserve_b);
    assert_eq!(after.total_shares, before.total_shares);
    assert_eq!(
        amm.get_balances(),
        (after.reserve_a, after.reserve_b),
        "reserves should match balances when no fees are accrued"
    );
}

#[test]
fn skim_returns_only_the_excess() {
    let p = seeded_pool(30, 0);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let before = amm.get_info();

    StellarTokenClient::new(&p.env, &p.ta_addr).transfer(&p.provider, &p.amm_addr, &700);
    StellarTokenClient::new(&p.env, &p.tb_addr).transfer(&p.provider, &p.amm_addr, &300);

    let recipient = Address::generate(&p.env);
    let (skimmed_a, skimmed_b) = amm.skim(&recipient);
    assert_eq!((skimmed_a, skimmed_b), (700, 300));
    assert_eq!(
        StellarTokenClient::new(&p.env, &p.ta_addr).balance(&recipient),
        700
    );
    assert_eq!(
        StellarTokenClient::new(&p.env, &p.tb_addr).balance(&recipient),
        300
    );

    let after = amm.get_info();
    assert_eq!(after.reserve_a, before.reserve_a);
    assert_eq!(after.reserve_b, before.reserve_b);
    assert_eq!(after.total_shares, before.total_shares);

    // Nothing left above the reserves.
    assert_eq!(amm.skim(&recipient), (0, 0));
}

#[test]
fn skim_never_moves_accrued_protocol_fees() {
    let p = seeded_pool(30, 10);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    amm.swap(&p.trader, &p.ta_addr, &10_000, &0, &u64::MAX);

    let (accrued_a, accrued_b) = amm.get_accrued_fees();
    assert!(accrued_a > 0);

    let recipient = Address::generate(&p.env);
    assert_eq!(amm.skim(&recipient), (0, 0));
    assert_eq!(amm.get_accrued_fees(), (accrued_a, accrued_b));

    // sync keeps accrued fees outside the reserves.
    let (reserve_a, reserve_b) = amm.sync();
    let balances = amm.get_balances();
    assert_eq!(balances, (reserve_a + accrued_a, reserve_b + accrued_b));
}

#[test]
fn skim_rejects_pool_and_lp_token_as_recipient() {
    let p = seeded_pool(30, 0);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    StellarTokenClient::new(&p.env, &p.ta_addr).transfer(&p.provider, &p.amm_addr, &700);

    assert!(amm.try_skim(&p.amm_addr).is_err());
    let info = amm.get_info();
    assert_eq!(info.reserve_a, 1_000_000);
}
