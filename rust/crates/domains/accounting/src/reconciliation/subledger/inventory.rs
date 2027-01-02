//! Inventory sub-ledger: posted value movements tie to accepted stock quantities by lot. Stock without cost evidence is
//! kept apart, with no value made up for it.

use vimbai_common::Money;

pub struct Lot {
    pub quantity: Money,
    pub unit_cost: Option<Money>,
}

pub fn split(lots: &[Lot]) -> (Money, Money, Money) {
    let mut costed_quantity = Money::zero();
    let mut value = Money::zero();
    let mut uncosted = Money::zero();
    for lot in lots {
        match &lot.unit_cost {
            Some(cost) => {
                costed_quantity = costed_quantity.plus(&lot.quantity);
                value = value.plus(&lot.quantity.times(cost));
            }
            None => uncosted = uncosted.plus(&lot.quantity),
        }
    }
    (costed_quantity, value, uncosted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_costed_units_and_one_uncosted() {
        let money = |text: &str| Money::parse(text).unwrap();
        let lots = vec![
            Lot {
                quantity: money("3"),
                unit_cost: Some(money("5")),
            },
            Lot {
                quantity: money("1"),
                unit_cost: None,
            },
        ];
        assert_eq!(split(&lots), (money("3"), money("15"), money("1")));
    }
}
