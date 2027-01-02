//! Materiality: the approved threshold for a unit is applied to the relevant population, with related items added
//! together first. Being immaterial never lets anyone change an original fact or skip a posting check.

use vimbai_common::Money;

pub fn material(related_items: &[Money], threshold: &Money) -> bool {
    let total = related_items
        .iter()
        .fold(Money::zero(), |sum, item| sum.plus(&item.abs()));
    !total.minus(threshold).is_negative()
}

/// Materiality is information; it never grants a bypass.
pub fn may_skip_checks(_material: bool) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn related_small_items_are_added_before_judging() {
        let threshold = Money::parse("100").unwrap();
        assert!(!material(&[Money::parse("40").unwrap()], &threshold));
        assert!(material(
            &[Money::parse("40").unwrap(), Money::parse("70").unwrap()],
            &threshold
        ));
        assert!(!may_skip_checks(false));
    }
}
