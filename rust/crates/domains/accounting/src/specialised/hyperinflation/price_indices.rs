//! Price indices: an approved series version, an observation period, and stated handling for gaps. Nothing is
//! extrapolated.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub struct Series {
    pub version: String,
    pub observations: BTreeMap<String, Money>,
}

pub fn index<'a>(series: &'a Series, period: &str) -> Result<&'a Money, String> {
    series.observations.get(period).ok_or_else(|| {
        format!(
            "Series {} has no observation for {period}; it is not guessed.",
            series.version
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_is_not_filled_in() {
        let series = Series {
            version: "cpi-v3".into(),
            observations: BTreeMap::from([("2026-12".to_string(), Money::parse("250").unwrap())]),
        };
        assert!(index(&series, "2026-12").is_ok());
        assert!(index(&series, "2027-01").is_err());
    }
}
