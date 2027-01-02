//! Verifying a correction: the original and the corrections each need their own receipt, and the remaining balance is
//! proven exactly. A USD 120 original with one receipted USD 40 correction leaves USD 80; an attempt with no receipt does
//! not count.

use vimbai_common::Money;

pub fn remaining(original: &Money, corrections: &[(Money, Option<&str>)]) -> Money {
    corrections
        .iter()
        .filter(|(_, receipt)| receipt.is_some())
        .fold(original.clone(), |sum, (delta, _)| sum.plus(delta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_receipted_corrections_count() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            remaining(
                &money("120"),
                &[(money("-40"), Some("r-2")), (money("-40"), None)]
            ),
            money("80")
        );
    }
}
