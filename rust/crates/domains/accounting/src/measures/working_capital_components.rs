//! Working capital as a measure: current assets and liabilities mapped by the approved basis and scope before one is taken
//! from the other. A current asset of USD 80 and a liability of USD 30 give USD 50; an unmapped EUR 5 is held apart.

use vimbai_common::Money;

pub fn working_capital(rows: &[(&str, bool, &str, Money)], currency: &str) -> (Money, Vec<Money>) {
    let mut net = Money::zero();
    let mut held = Vec::new();
    for (kind, mapped, row_currency, amount) in rows {
        if !mapped || *row_currency != currency {
            held.push(amount.clone());
            continue;
        }
        net = if *kind == "asset" {
            net.plus(amount)
        } else {
            net.minus(amount)
        };
    }
    (net, held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmapped_amounts_are_held_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (net, held) = working_capital(
            &[
                ("asset", true, "USD", money("80")),
                ("liability", true, "USD", money("30")),
                ("asset", false, "EUR", money("5")),
            ],
            "USD",
        );
        assert_eq!((net, held), (money("50"), vec![money("5")]));
    }
}
