//! Understandability: a short explanation of the treatment in plain words, with its evidence trail. Explaining never
//! changes what a number means.

use vimbai_common::Money;

pub fn explain(treatment: &str, amount: &Money, evidence: &[&str]) -> String {
    format!(
        "{} of {} is treated as {treatment}, on {}.",
        "An amount",
        amount.to_every_place(),
        evidence.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_explanation_keeps_the_figure() {
        let text = explain("revenue", &Money::parse("25.50").unwrap(), &["invoice 7"]);
        assert!(text.contains("25.5") && text.contains("invoice 7"));
    }
}
