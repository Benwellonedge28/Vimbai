//! Consistency checks: the domain's evidence and the journal's are linked by stable identity and their balances compared.
//! A divergence is shown; neither side is rewritten.

use vimbai_common::Money;

pub fn diverged<'a>(domain: &[(&'a str, Money)], journal: &[(&str, Money)]) -> Vec<&'a str> {
    domain
        .iter()
        .filter(|(id, amount)| {
            journal
                .iter()
                .find(|(held, _)| held == id)
                .is_none_or(|(_, held_amount)| held_amount != amount)
        })
        .map(|(id, _)| *id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divergence_is_reported() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            diverged(
                &[("e1", money("5")), ("e2", money("7"))],
                &[("e1", money("5")), ("e2", money("8"))]
            ),
            vec!["e2"]
        );
    }
}
