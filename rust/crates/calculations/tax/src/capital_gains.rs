//! tax-calculation-service `/calculate/capital-gains`: 20% long-term
//! (>365 days), 35% short-term; losses floored at zero gain.

use serde::Serialize;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::hundredths;

#[derive(Debug, Clone, Serialize)]
pub struct CapitalGainsResult {
    pub company_id: String,
    pub asset_name: String,
    #[serde(serialize_with = "two_places")]
    pub gain: Money,
    pub is_long_term: bool,
    pub rate: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_owed: Money,
    pub fiscal_year: i64,
}

pub fn capital_gains_tax(
    company_id: &str,
    asset_name: &str,
    purchase_price: &Money,
    sale_price: &Money,
    holding_period_days: i64,
    fiscal_year: i64,
) -> CapitalGainsResult {
    let gain = sale_price.minus(purchase_price).max_zero();
    let is_long_term = holding_period_days > 365;
    let rate = hundredths(if is_long_term { 20 } else { 35 });

    CapitalGainsResult {
        company_id: company_id.to_string(),
        asset_name: asset_name.to_string(),
        tax_owed: gain.times(&rate).round(2),
        gain,
        is_long_term,
        rate,
        fiscal_year,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn long_term_twenty_percent() {
        let r = capital_gains_tax("c1", "property", &m("100000"), &m("150000"), 400, 2026);
        assert!(r.is_long_term);
        assert_eq!(r.gain, m("50000"));
        assert_eq!(r.tax_owed, m("10000"));
    }

    #[test]
    fn exactly_365_days_is_short_term() {
        let r = capital_gains_tax("c1", "shares", &m("100000"), &m("150000"), 365, 2026);
        assert!(!r.is_long_term);
        assert_eq!(r.tax_owed, m("17500"));
    }

    #[test]
    fn loss_produces_zero_gain_and_zero_tax() {
        let r = capital_gains_tax("c1", "shares", &m("100000"), &m("80000"), 500, 2026);
        assert_eq!(r.gain, m("0"));
        assert_eq!(r.tax_owed, m("0"));
    }
}
