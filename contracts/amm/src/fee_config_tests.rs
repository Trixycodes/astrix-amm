//! Tests for fee-recipient rotation and the consolidated fee-config view.

extern crate std;

use super::*;
use crate::tests::{create_sac, setup};
use soroban_sdk::{testutils::Address as _, Address};

#[test]
fn fee_config_reports_every_fee() {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, _ta_sac) = create_sac(&env, &admin);
    let (tb, _tb_sac) = create_sac(&env, &admin);
    let amm = AmmPoolClient::new(&env, &amm_addr);
    amm.initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &30_i128,
        &admin,
        &10_i128,
    );

    let config = amm.get_fee_config();
    assert_eq!(config.fee_bps, 30);
    assert_eq!(config.protocol_fee_bps, 10);
    assert_eq!(config.flash_loan_fee_bps, 30);
    assert_eq!(config.lp_rebate_bps, 0);
    assert_eq!(config.fee_recipient, admin);
    assert_eq!(amm.get_fee_recipient(), admin);
}

#[test]
fn admin_can_rotate_the_fee_recipient_without_touching_rates() {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, _ta_sac) = create_sac(&env, &admin);
    let (tb, _tb_sac) = create_sac(&env, &admin);
    let amm = AmmPoolClient::new(&env, &amm_addr);
    amm.initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &30_i128,
        &admin,
        &10_i128,
    );

    let new_recipient = Address::generate(&env);
    amm.set_fee_recipient(&admin, &new_recipient);

    let config = amm.get_fee_config();
    assert_eq!(config.fee_recipient, new_recipient);
    assert_eq!(config.fee_bps, 30, "rates must not change");
    assert_eq!(config.protocol_fee_bps, 10, "rates must not change");
}

#[test]
fn only_admin_can_rotate_and_not_to_the_pool() {
    let (env, admin, amm_addr, lp_addr, _) = setup();
    let (ta, _ta_sac) = create_sac(&env, &admin);
    let (tb, _tb_sac) = create_sac(&env, &admin);
    let amm = AmmPoolClient::new(&env, &amm_addr);
    amm.initialize(
        &admin,
        &ta.address,
        &tb.address,
        &lp_addr,
        &30_i128,
        &admin,
        &10_i128,
    );

    let stranger = Address::generate(&env);
    assert!(amm.try_set_fee_recipient(&stranger, &stranger).is_err());
    assert!(amm.try_set_fee_recipient(&admin, &amm_addr).is_err());
    assert!(amm.try_set_fee_recipient(&admin, &lp_addr).is_err());
    assert_eq!(amm.get_fee_recipient(), admin);
}
