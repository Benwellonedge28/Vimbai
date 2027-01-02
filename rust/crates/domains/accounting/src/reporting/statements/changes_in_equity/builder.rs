//! Building changes in equity: opening equity is carried through posted movements to closing, and the closing figure must
//! match the ledger's.

use vimbai_common::Money;

use super::movements::{effect_on_total, Movement};

pub fn build(
    opening: &Money,
    movements: &[(Movement, Money)],
    ledger_closing: &Money,
) -> Result<Money, String> {
    let closing = movements
        .iter()
        .fold(opening.clone(), |sum, (movement, amount)| {
            sum.plus(&effect_on_total(*movement, amount))
        });
    if &closing != ledger_closing {
        return Err(format!(
            "The movements reach {} but the ledger shows {}.",
            closing.to_every_place(),
            ledger_closing.to_every_place()
        ));
    }
    Ok(closing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_through_movements_reaches_closing() {
        let money = |text: &str| Money::parse(text).unwrap();
        let movements = [
            (Movement::Result, money("75")),
            (Movement::Distribution, money("20")),
            (Movement::ReserveTransfer, money("10")),
        ];
        assert_eq!(
            build(&money("500"), &movements, &money("555")).unwrap(),
            money("555")
        );
        assert!(build(&money("500"), &movements, &money("565")).is_err());
    }
}
