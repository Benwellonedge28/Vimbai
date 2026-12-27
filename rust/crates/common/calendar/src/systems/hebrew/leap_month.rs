//! Which years have a second Adar.

/// Seven years in every nineteen.
pub(in crate::systems) fn is_leap(year: i64) -> bool {
    (7 * year + 1).rem_euclid(19) < 7
}

#[cfg(test)]
mod tests {
    #[test]
    fn seven_years_in_nineteen_are_leap_years() {
        let leap = (5777..5796).filter(|year| super::is_leap(*year));
        assert_eq!(
            leap.collect::<Vec<_>>(),
            [5779, 5782, 5784, 5787, 5790, 5793, 5795]
        );
    }
}
