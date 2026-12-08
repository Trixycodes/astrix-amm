//! Tests for liquidity previews.

extern crate std;

use super::*;
use crate::tests::{create_sac, setup, setup_pool};
use soroban_sdk::{testutils::Address as _, Address};

struct QuotePool {
    env: Env,
    amm_addr: Address,
    provider: Address,
}

fn seeded_pool(amount_a: i128, amount_b: i128) -> QuotePool {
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
        &amount_a,
        &amount_b,
        &0,
        &u64::MAX,
    );

    drop((ta, ta_sac, tb, tb_sac));

    QuotePool {
        env,
        amm_addr,
        provider,
    }
}

#[test]
fn add_liquidity_quote_matches_execution() {
    let p = seeded_pool(1_000_000, 1_000_000);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let before = amm.get_info();

    // Skewed deposit: token_b is the limiting side.
    let quote = amm.quote_add_liquidity(&100_000, &50_000);
    assert_eq!(quote.amount_b, 50_000);
    assert_eq!(quote.refund_b, 0);
    assert!(quote.refund_a > 0, "excess token_a should be refunded");
    assert_eq!(quote.amount_a + quote.refund_a, 100_000);

    let minted = amm.add_liquidity(&p.provider, &100_000, &50_000, &0, &u64::MAX);
    assert_eq!(minted, quote.shares);

    let after = amm.get_info();
    assert_eq!(after.reserve_a - before.reserve_a, quote.amount_a);
    assert_eq!(after.reserve_b - before.reserve_b, quote.amount_b);
    assert_eq!(after.total_shares - before.total_shares, quote.shares);
}

#[test]
fn first_deposit_quote_accounts_for_locked_liquidity() {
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
    let quote = amm.quote_add_liquidity(&1_000_000, &1_000_000);
    assert_eq!(quote.amount_a, 1_000_000);
    assert_eq!(quote.amount_b, 1_000_000);
    assert_eq!(quote.refund_a, 0);
    assert_eq!(quote.refund_b, 0);
    // sqrt(1e6 * 1e6) = 1e6, minus the 1_000 shares locked forever.
    assert_eq!(quote.shares, 999_000);
}

#[test]
fn remove_liquidity_quote_matches_execution() {
    let p = seeded_pool(1_000_000, 1_000_000);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let shares = amm.shares_of(&p.provider) / 4;

    let quote = amm.quote_remove_liquidity(&shares);
    assert_eq!(quote.shares, shares);

    let (out_a, out_b) = amm.remove_liquidity(&p.provider, &shares, &0, &0, &u64::MAX);
    assert_eq!((out_a, out_b), (quote.amount_a, quote.amount_b));
}

#[test]
fn remove_liquidity_one_sided_quote_matches_execution_for_both_tokens() {
    // Burning an eighth of the shares withdraws 125,000 A and 500,000 B
    // before the internal swap. At 30 bps, the swap adds 109,087 A or 436,351 B.
    for (withdraw_token_a, expected_out) in [(true, 234_087), (false, 936_351)] {
        let p = seeded_pool(1_000_000, 4_000_000);
        let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
        let info = amm.get_info();
        let shares = info.total_shares / 8;
        let (token_out, other_token) = if withdraw_token_a {
            (&info.token_a, &info.token_b)
        } else {
            (&info.token_b, &info.token_a)
        };
        let out_token = SepTokenClient::new(&p.env, token_out);
        let other_token = SepTokenClient::new(&p.env, other_token);
        let out_before = out_token.balance(&p.provider);
        let other_before = other_token.balance(&p.provider);

        let quote = amm.quote_remove_liquidity_one_sided(&shares, token_out);
        assert_eq!(quote, expected_out);

        let withdrawn =
            amm.remove_liquidity_one_sided(&p.provider, &shares, token_out, &quote, &u64::MAX);
        assert_eq!(withdrawn, quote);
        assert_eq!(out_token.balance(&p.provider) - out_before, quote);
        assert_eq!(other_token.balance(&p.provider), other_before);
    }
}

#[test]
fn remove_liquidity_one_sided_quote_rejects_nonpositive_shares() {
    let p = seeded_pool(1_000_000, 1_000_000);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let token_a = amm.get_info().token_a;

    for shares in [0, -1] {
        assert_eq!(
            amm.try_quote_remove_liquidity_one_sided(&shares, &token_a),
            Err(Ok(AmmError::ZeroAmount))
        );
    }
}

#[test]
fn remove_liquidity_one_sided_quote_rejects_empty_pool() {
    let p = setup_pool(30);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    assert_eq!(
        amm.try_quote_remove_liquidity_one_sided(&1, &p.ta_addr),
        Err(Ok(AmmError::EmptyPool))
    );
}

#[test]
fn remove_liquidity_one_sided_quote_rejects_shares_above_total() {
    let p = seeded_pool(1_000_000, 1_000_000);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);
    let info = amm.get_info();

    assert_eq!(
        amm.try_quote_remove_liquidity_one_sided(&(info.total_shares + 1), &info.token_a),
        Err(Ok(AmmError::InsufficientShares))
    );
}

#[test]
fn quotes_reject_invalid_inputs() {
    let p = seeded_pool(1_000_000, 1_000_000);
    let amm = AmmPoolClient::new(&p.env, &p.amm_addr);

    assert!(amm.try_quote_add_liquidity(&0, &1).is_err());
    assert!(amm.try_quote_add_liquidity(&1, &0).is_err());
    assert!(amm.try_quote_remove_liquidity(&0).is_err());
    let total_shares = amm.get_info().total_shares;
    assert!(amm.try_quote_remove_liquidity(&(total_shares + 1)).is_err());
}
