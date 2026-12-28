//! R&D tax credit: regular method against alternative simplified.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expenditure {
    pub category: String,
    pub description: String,
    pub amount: Money,
    pub qualifies: bool,
}

impl Expenditure {
    pub fn new(category: &str, amount: Money, qualifies: bool) -> Expenditure {
        Expenditure {
            category: category.to_string(),
            description: String::new(),
            amount,
            qualifies,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimRequest {
    pub company_id: String,
    pub fiscal_year: i32,
    pub expenditures: Vec<Expenditure>,
    pub credit_rate: Money,
    pub alternative_rate: Money,
}

/// So many hundredths.
fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

impl ClaimRequest {
    pub fn new(company_id: &str, fiscal_year: i32, expenditures: Vec<Expenditure>) -> ClaimRequest {
        ClaimRequest {
            company_id: company_id.to_string(),
            fiscal_year,
            expenditures,
            credit_rate: hundredths(15),
            alternative_rate: hundredths(20),
        }
    }

    pub fn with_rates(mut self, credit_rate: Money, alternative_rate: Money) -> ClaimRequest {
        self.credit_rate = credit_rate;
        self.alternative_rate = alternative_rate;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClaimResult {
    pub company_id: String,
    pub fiscal_year: i32,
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
    pub expenditure_breakdown: IndexMap<String, String>,
}

/// Compute a credit claim.
///
/// The recommendation keeps the service's tie-break: equal credits recommend
/// `alternative_simplified`, not `regular`.
pub fn calculate(request: &ClaimRequest) -> ClaimResult {
    let total = Money::sum(request.expenditures.iter().map(|e| &e.amount));
    let counted = || request.expenditures.iter().filter(|e| e.qualifies);
    let qualifying = Money::sum(counted().map(|e| &e.amount));
    let credit_regular = qualifying.times(&request.credit_rate);
    let credit_alternative = qualifying.times(&request.alternative_rate);

    // Categories keep first-seen order, as a dict built in a loop would.
    let mut breakdown: IndexMap<String, Money> = IndexMap::new();
    for expenditure in counted() {
        let sum = breakdown.entry(expenditure.category.clone()).or_default();
        *sum = sum.plus(&expenditure.amount);
    }
    let recommended = if credit_regular > credit_alternative {
        "regular"
    } else {
        "alternative_simplified"
    };

    ClaimResult {
        company_id: request.company_id.clone(),
        fiscal_year: request.fiscal_year,
        non_qualifying: total.minus(&qualifying),
        total_expenditure: total,
        qualifying_expenditure: qualifying,
        credit_regular,
        credit_alternative,
        recommended_method: recommended.to_string(),
        expenditure_breakdown: breakdown
            .into_iter()
            .map(|(category, amount)| (category, amount.to_fixed(2)))
            .collect(),
    }
}
