//! Identifiable net assets: the acquired assets and liabilities in scope, each valued, with anything not yet measured kept
//! as its own item rather than folded in.

use vimbai_common::Money;

pub struct Item {
    pub name: String,
    pub fair_value: Option<Money>,
}

pub fn net_assets(items: &[Item]) -> (Money, Vec<&str>) {
    let measured = items
        .iter()
        .filter_map(|item| item.fair_value.as_ref())
        .fold(Money::zero(), |sum, value| sum.plus(value));
    let unmeasured = items
        .iter()
        .filter(|item| item.fair_value.is_none())
        .map(|item| item.name.as_str())
        .collect();
    (measured, unmeasured)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmeasured_items_stay_visible() {
        let money = |text: &str| Money::parse(text).unwrap();
        let items = vec![
            Item {
                name: "plant".into(),
                fair_value: Some(money("700")),
            },
            Item {
                name: "loan".into(),
                fair_value: Some(money("-200")),
            },
            Item {
                name: "brand".into(),
                fair_value: None,
            },
        ];
        assert_eq!(net_assets(&items), (money("500"), vec!["brand"]));
    }
}
