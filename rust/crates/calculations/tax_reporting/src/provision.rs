//! Current and deferred tax, from temporary differences.

use serde::{Deserialize, Serialize};

use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporaryDifference {
    pub description: String,
    pub book_amount: Money,
    pub tax_amount: Money,
    /// `taxable` or `deductible`.
    pub r#type: String,
}

impl TemporaryDifference {
    pub fn new(
        description: &str,
        book_amount: Money,
        tax_amount: Money,
        kind: &str,
    ) -> TemporaryDifference {
        TemporaryDifference {
            description: description.to_string(),
            book_amount,
            tax_amount,
            r#type: kind.to_string(),
        }
    }

    fn difference(&self) -> Money {
        self.book_amount.minus(&self.tax_amount)
    }

    fn is_deductible(&self) -> bool {
        self.r#type == "deductible"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProvisionRequest {
    pub company_id: String,
    pub fiscal_year: i32,
    pub pre_tax_income: Money,
    pub statutory_rate: Money,
    pub permanent_differences: Money,
    pub temp_differences: Vec<TemporaryDifference>,
    pub loss_carryforward: Money,
    pub valuation_allowance: Money,
}

impl ProvisionRequest {
    pub fn new(company_id: &str, fiscal_year: i32, pre_tax_income: Money) -> ProvisionRequest {
        ProvisionRequest {
            company_id: company_id.to_string(),
            fiscal_year,
            pre_tax_income,
            statutory_rate: Money::from_i64(25).over(&Money::from_i64(100)),
            permanent_differences: Money::zero(),
            temp_differences: Vec::new(),
            loss_carryforward: Money::zero(),
            valuation_allowance: Money::zero(),
        }
    }

    pub fn with_rate(mut self, statutory_rate: Money) -> ProvisionRequest {
        self.statutory_rate = statutory_rate;
        self
    }

    pub fn with_permanent_differences(mut self, amount: Money) -> ProvisionRequest {
        self.permanent_differences = amount;
        self
    }

    pub fn with_temporary_differences(
        mut self,
        differences: Vec<TemporaryDifference>,
    ) -> ProvisionRequest {
        self.temp_differences = differences;
        self
    }

    pub fn with_loss_carryforward(mut self, amount: Money) -> ProvisionRequest {
        self.loss_carryforward = amount;
        self
    }

    pub fn with_valuation_allowance(mut self, amount: Money) -> ProvisionRequest {
        self.valuation_allowance = amount;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProvisionResult {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(serialize_with = "two_places")]
    pub current_tax_expense: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_expense: Money,
    #[serde(serialize_with = "two_places")]
    pub total_tax_expense: Money,
    pub effective_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_liabilities: Money,
    #[serde(serialize_with = "two_places")]
    pub net_deferred_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub valuation_allowance: Money,
    #[serde(serialize_with = "two_places")]
    pub loss_carryforward_utilized: Money,
    pub statutory_rate: Money,
}

/// Compute the provision.
///
/// Preserved: the deferred movement is `dtl - dta`, so a book with larger
/// deductible differences (a net deferred tax asset) reports a *negative*
/// deferred expense. That is the sign convention the posting rules expect.
pub fn calculate(request: &ProvisionRequest) -> ProvisionResult {
    let mut taxable_income = request.pre_tax_income.plus(&request.permanent_differences);
    let mut dta = Money::zero();
    let mut dtl = Money::zero();
    for item in &request.temp_differences {
        let difference = item.difference();
        let deferred = difference.abs().times(&request.statutory_rate);
        if item.is_deductible() {
            taxable_income = taxable_income.minus(&difference);
            dta = dta.plus(&deferred);
        } else {
            taxable_income = taxable_income.plus(&difference);
            dtl = dtl.plus(&deferred);
        }
    }

    let room = taxable_income.max_zero();
    let available = request.loss_carryforward.max_zero();
    let utilized = if available < room { available } else { room };
    let current_tax = taxable_income
        .minus(&utilized)
        .max_zero()
        .times(&request.statutory_rate);

    let deferred_tax = dtl.minus(&dta);
    let total_tax = current_tax.plus(&deferred_tax);
    let effective_rate = if request.pre_tax_income.is_zero() {
        Money::zero()
    } else {
        total_tax.over(&request.pre_tax_income).round(4)
    };

    ProvisionResult {
        company_id: request.company_id.clone(),
        fiscal_year: request.fiscal_year,
        current_tax_expense: current_tax,
        deferred_tax_expense: deferred_tax,
        total_tax_expense: total_tax,
        effective_rate,
        net_deferred_tax: dta.minus(&dtl).minus(&request.valuation_allowance),
        deferred_tax_assets: dta,
        deferred_tax_liabilities: dtl,
        valuation_allowance: request.valuation_allowance.clone(),
        loss_carryforward_utilized: utilized,
        statutory_rate: request.statutory_rate.clone(),
    }
}
