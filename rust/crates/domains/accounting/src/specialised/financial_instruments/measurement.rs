//! Measuring an instrument: the qualified measurement basis and how its movement is attributed. Market observations are
//! used as the owner gave them, never recalculated here.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Measured {
    Value(Money),
    Unresolved(String),
}

pub fn measure(
    qualified_revision_value: Option<&str>,
    _price_observation: Option<&str>,
) -> Measured {
    match qualified_revision_value.map(Money::parse) {
        Some(Ok(value)) => Measured::Value(value),
        Some(Err(error)) => Measured::Unresolved(error.to_string()),
        None => Measured::Unresolved("No qualified accounting measurement revision.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_qualified_revision_measures() {
        assert_eq!(
            measure(Some("48.50"), Some("50")),
            Measured::Value(Money::parse("48.50").unwrap())
        );
    }
}
