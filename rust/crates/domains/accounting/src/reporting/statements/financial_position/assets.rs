//! Assets on the statement: carrying amounts by class, only where the measurement evidence behind them qualifies and the
//! reader's scope allows.

use vimbai_common::Money;

use super::super::super::Figure;

pub struct AssetBalance {
    pub class: String,
    pub carrying: Money,
    pub measurement_qualified: bool,
    pub in_scope: bool,
}

pub fn assets(balances: &[AssetBalance]) -> Figure {
    let mut known = Money::zero();
    let mut missing = Vec::new();
    for balance in balances.iter().filter(|balance| balance.in_scope) {
        if balance.measurement_qualified {
            known = known.plus(&balance.carrying);
        } else {
            missing.push(format!("measurement of {}", balance.class));
        }
    }
    if missing.is_empty() {
        Figure::Qualified(known)
    } else {
        Figure::Incomplete { known, missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmeasured_class_leaves_assets_incomplete() {
        let money = |text: &str| Money::parse(text).unwrap();
        let cash = AssetBalance {
            class: "cash".into(),
            carrying: money("100"),
            measurement_qualified: true,
            in_scope: true,
        };
        let land = AssetBalance {
            class: "land".into(),
            carrying: money("900"),
            measurement_qualified: false,
            in_scope: true,
        };
        assert_eq!(assets(std::slice::from_ref(&cash)), Figure::money("100"));
        assert!(assets(&[cash, land]).qualified().is_none());
    }
}
