//! r-and-d-tax-service `/calculate`: regular vs simplified credit.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expenditure {
    pub category: String,
    pub amount: Money,
    #[serde(default)]
    pub qualifies: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RdClaimResult {
    pub company_id: String,
    pub fiscal_year: i64,
    #[serde(serialize_with = "two_places")]
    pub total_expenditure: Money,
    #[serde(serialize_with = "two_places")]
    pub qualifying_expenditure: Money,
    #[serde(serialize_with = "two_places")]
    pub non_qualifying: Money,
    #[serde(serialize_with = "two_places")]
    pub credit_regular: Money,
    #[serde(serialize_with = "two_places")]
    pub credit_alternative: Money,
    pub recommended_method: String,
    pub expenditure_breakdown: BTreeMap<String, Money>,
}

pub fn rd_credit_claim(
    company_id: &str,
    fiscal_year: i64,
    expenditures: &[Expenditure],
    credit_rate: &Money,
    alternative_rate: &Money,
) -> RdClaimResult {
    let mut breakdown: BTreeMap<String, Money> = BTreeMap::new();
    for e in expenditures.iter().filter(|e| e.qualifies) {
        let held = breakdown.entry(e.category.clone()).or_default();
        *held = held.plus(&e.amount);
    }
    let total = Money::sum(expenditures.iter().map(|e| &e.amount));
    let qualifying = Money::sum(breakdown.values());
    let credit_reg = qualifying.times(credit_rate);
    let credit_alt = qualifying.times(alternative_rate);

    // Equal credits go to the alternative.
    let recommended = if credit_reg > credit_alt {
        "regular"
    } else {
        "alternative_simplified"
    };

    RdClaimResult {
        company_id: company_id.to_string(),
        fiscal_year,
        non_qualifying: total.minus(&qualifying).round(2),
        total_expenditure: total.round(2),
        qualifying_expenditure: qualifying.round(2),
        credit_regular: credit_reg.round(2),
        credit_alternative: credit_alt.round(2),
        recommended_method: recommended.to_string(),
        expenditure_breakdown: breakdown
            .into_iter()
            .map(|(k, v)| (k, v.round(2)))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn exp() -> Vec<Expenditure> {
        vec![
            Expenditure {
                category: "salaries".into(),
                amount: m("100000"),
                qualifies: true,
            },
            Expenditure {
                category: "salaries".into(),
                amount: m("50000"),
                qualifies: true,
            },
            Expenditure {
                category: "equipment".into(),
                amount: m("80000"),
                qualifies: true,
            },
            Expenditure {
                category: "marketing".into(),
                amount: m("20000"),
                qualifies: false,
            },
        ]
    }

    #[test]
    fn qualifying_split_and_breakdown() {
        let r = rd_credit_claim("c1", 2026, &exp(), &m("0.20"), &m("0.14"));
        assert_eq!(r.total_expenditure, m("250000"));
        assert_eq!(r.qualifying_expenditure, m("230000"));
        assert_eq!(r.non_qualifying, m("20000"));
        assert_eq!(r.expenditure_breakdown["salaries"], m("150000"));
        assert_eq!(r.expenditure_breakdown["equipment"], m("80000"));
        assert!(!r.expenditure_breakdown.contains_key("marketing"));
    }

    #[test]
    fn regular_credit_wins() {
        let r = rd_credit_claim("c1", 2026, &exp(), &m("0.20"), &m("0.14"));
        assert_eq!(r.credit_regular, m("46000"));
        assert_eq!(r.credit_alternative, m("32200"));
        assert_eq!(r.recommended_method, "regular");
    }

    #[test]
    fn tie_goes_to_alternative() {
        // Python: regular only when strictly greater; tie -> alternative
        let r = rd_credit_claim("c1", 2026, &exp(), &m("0.15"), &m("0.15"));
        assert_eq!(r.recommended_method, "alternative_simplified");
    }
}
