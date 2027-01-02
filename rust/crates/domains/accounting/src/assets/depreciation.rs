//! Depreciation of asset components: the method is chosen and posting eligibility checked against the register revision
//! and the charge already committed. Rebuilding a period that has a committed receipt returns that receipt, never a
//! second charge.

pub mod method;
pub mod reducing_balance;
pub mod residual_value;
pub mod schedules;
pub mod straight_line;
pub mod units_of_production;
pub mod useful_life;

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Charge {
    AlreadyPosted(String),
    Intent { asset: String, period: String },
}

pub fn charge(committed: &BTreeMap<(String, String), String>, asset: &str, period: &str) -> Charge {
    match committed.get(&(asset.to_owned(), period.to_owned())) {
        Some(receipt) => Charge::AlreadyPosted(receipt.clone()),
        None => Charge::Intent {
            asset: asset.into(),
            period: period.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilding_a_posted_period_returns_its_receipt() {
        let committed = BTreeMap::from([(("A1".to_string(), "P1".to_string()), "J1".to_string())]);
        assert_eq!(
            charge(&committed, "A1", "P1"),
            Charge::AlreadyPosted("J1".into())
        );
        assert_eq!(
            charge(&committed, "A1", "P1"),
            Charge::AlreadyPosted("J1".into())
        );
        assert!(matches!(
            charge(&committed, "A1", "P2"),
            Charge::Intent { .. }
        ));
    }
}
