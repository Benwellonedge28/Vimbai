//! The rate date: the date the policy names, at its cutoff. A quote from after the date is never used as a fallback.

use super::Rate;

pub fn on_or_before<'a>(rates: &'a [&'a Rate], date: &str) -> Option<&'a Rate> {
    rates
        .iter()
        .filter(|rate| rate.on.as_str() <= date)
        .max_by(|a, b| a.on.cmp(&b.on))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::super::rate;
    use super::*;

    #[test]
    fn a_future_quote_is_not_used() {
        let later = rate("initial", "2027-01-10", "1.2", 1);
        assert!(on_or_before(&[&later], "2027-01-05").is_none());
        let earlier = rate("initial", "2027-01-04", "1.1", 1);
        assert_eq!(
            on_or_before(&[&later, &earlier], "2027-01-05").unwrap().on,
            "2027-01-04"
        );
    }
}
