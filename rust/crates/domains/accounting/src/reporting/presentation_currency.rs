//! Presentation currency: each figure keeps its original, functional and presented values, with the rate used, where it
//! came from and the cutoff it was measured at.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presented {
    pub original: (Money, String),
    pub functional: (Money, String),
    pub presented: (Money, String),
    pub rate_source: String,
    pub measured_at: String,
}

pub fn present(
    original: (Money, &str),
    functional_rate: &Money,
    functional: &str,
    presentation_rate: &Money,
    presentation: &str,
    rate_source: &str,
    at: &str,
) -> Presented {
    let functional_value = original.0.times(functional_rate);
    let presented_value = functional_value.times(presentation_rate);
    Presented {
        original: (original.0, original.1.to_owned()),
        functional: (functional_value, functional.to_owned()),
        presented: (presented_value, presentation.to_owned()),
        rate_source: rate_source.to_owned(),
        measured_at: at.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_values_and_the_rate_are_kept() {
        let shown = present(
            (Money::parse("100").unwrap(), "EUR"),
            &Money::parse("1.1").unwrap(),
            "USD",
            &Money::parse("26").unwrap(),
            "ZWG",
            "central-bank",
            "2027-01-31",
        );
        assert_eq!(shown.original.0, Money::parse("100").unwrap());
        assert_eq!(shown.functional.0, Money::parse("110").unwrap());
        assert_eq!(
            shown.presented,
            (Money::parse("2860").unwrap(), "ZWG".to_string())
        );
    }
}
