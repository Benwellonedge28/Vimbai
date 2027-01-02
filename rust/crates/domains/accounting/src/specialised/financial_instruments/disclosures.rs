//! Instrument disclosures: exposure, risk and valuation history tied to the report's cut. A disclosure never stands in
//! for a booked balance.

use vimbai_common::Money;

pub struct Exposure {
    pub instrument: String,
    pub booked: Money,
    pub disclosed: Money,
}

pub fn check(exposures: &[Exposure]) -> Vec<&str> {
    exposures
        .iter()
        .filter(|exposure| exposure.booked != exposure.disclosed)
        .map(|exposure| exposure.instrument.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disclosed_figures_must_match_the_books() {
        let money = |text: &str| Money::parse(text).unwrap();
        let exposures = vec![
            Exposure {
                instrument: "bond-1".into(),
                booked: money("100"),
                disclosed: money("100"),
            },
            Exposure {
                instrument: "swap-1".into(),
                booked: money("0"),
                disclosed: money("20"),
            },
        ];
        assert_eq!(check(&exposures), vec!["swap-1"]);
    }
}
