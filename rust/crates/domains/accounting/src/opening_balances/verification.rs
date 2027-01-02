//! Verifying the opening: the journal and effect that actually resulted, and the mapped position, are compared with the
//! original scope and the source edition kept.

use vimbai_common::Money;

pub fn verified(
    expected: &[(&str, Money)],
    resulting: &[(&str, Money)],
    source_edition: u32,
    kept_edition: u32,
) -> bool {
    source_edition == kept_edition
        && expected.len() == resulting.len()
        && expected.iter().all(|(account, amount)| {
            resulting
                .iter()
                .any(|(other, value)| other == account && value == amount)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_must_match_the_source_edition() {
        let money = |text: &str| Money::parse(text).unwrap();
        let expected = [("bank", money("500"))];
        assert!(verified(&expected, &[("bank", money("500"))], 2, 2));
        assert!(!verified(&expected, &[("bank", money("500"))], 3, 2));
        assert!(!verified(&expected, &[("bank", money("499"))], 2, 2));
    }
}
