//! Defined benefit pension: DBO roll-forward, plan assets, and the net interest.

use serde::Serialize;
use serde_json::{json, Value};

use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::consolidation::shown;

#[derive(Debug, Clone, PartialEq)]
pub struct PensionRequest {
    pub company_id: String,
    pub fiscal_year: i32,
    pub plan_name: String,
    pub obligation_beginning: Money,
    pub service_cost: Money,
    pub interest_cost: Money,
    pub benefits_paid: Money,
    pub actuarial_gain_loss: Money,
    pub past_service_cost: Money,
    pub plan_assets_beginning: Money,
    pub contributions: Money,
    pub expected_return: Money,
    /// What the plan really earned. Nothing sent is not the same as nothing earned.
    pub actual_return: Option<Money>,
    pub benefits_paid_from_assets: Money,
}

impl PensionRequest {
    pub fn new(
        company_id: &str,
        fiscal_year: i32,
        plan_name: &str,
        obligation_beginning: Money,
        plan_assets_beginning: Money,
    ) -> PensionRequest {
        PensionRequest {
            company_id: company_id.to_string(),
            fiscal_year,
            plan_name: plan_name.to_string(),
            obligation_beginning,
            service_cost: Money::zero(),
            interest_cost: Money::zero(),
            benefits_paid: Money::zero(),
            actuarial_gain_loss: Money::zero(),
            past_service_cost: Money::zero(),
            plan_assets_beginning,
            contributions: Money::zero(),
            expected_return: Money::zero(),
            actual_return: None,
            benefits_paid_from_assets: Money::zero(),
        }
    }

    pub fn with_costs(
        mut self,
        service_cost: Money,
        interest_cost: Money,
        past_service_cost: Money,
    ) -> PensionRequest {
        self.service_cost = service_cost;
        self.interest_cost = interest_cost;
        self.past_service_cost = past_service_cost;
        self
    }

    pub fn with_benefits(mut self, paid_from_plan: Money) -> PensionRequest {
        self.benefits_paid = paid_from_plan.clone();
        self.benefits_paid_from_assets = paid_from_plan;
        self
    }

    pub fn with_actuarial(mut self, gain_loss: Money) -> PensionRequest {
        self.actuarial_gain_loss = gain_loss;
        self
    }

    pub fn with_assets(
        mut self,
        contributions: Money,
        expected_return: Money,
        actual_return: Money,
    ) -> PensionRequest {
        self.contributions = contributions;
        self.expected_return = expected_return;
        self.actual_return = Some(actual_return);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PensionResult {
    pub company_id: String,
    pub plan_name: String,
    pub fiscal_year: i32,
    #[serde(serialize_with = "two_places")]
    pub dbo_end: Money,
    #[serde(serialize_with = "two_places")]
    pub plan_assets_end: Money,
    #[serde(serialize_with = "two_places")]
    pub funded_position: Money,
    #[serde(serialize_with = "two_places")]
    pub net_defined_benefit_liability: Money,
    #[serde(serialize_with = "two_places")]
    pub current_service_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub interest_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub net_interest: Money,
    #[serde(serialize_with = "two_places")]
    pub remeasurements: Money,
    #[serde(serialize_with = "two_places")]
    pub total_pension_expense: Money,
    #[serde(serialize_with = "two_places")]
    pub oci_actuarial_gain_loss: Money,
    /// The plan's real return was not sent, so the expected one stands in for it.
    pub actual_return_missing: bool,
    pub balance_sheet_entry: Value,
}

/// Roll the plan forward one year.
///
/// When `actual_return` is not sent the expected return stands in for it, and the answer says so. A return of zero is a
/// real one. `remeasurements` is a loss when positive: a larger promise adds to it, and a return above the expected one
/// takes from it.
/// The funded position is assets minus obligation, and only the deficit becomes
/// a liability, so a surplus never shows as a negative liability.
pub fn calculate(request: &PensionRequest) -> PensionResult {
    let dbo_end = Money::sum([
        &request.obligation_beginning,
        &request.service_cost,
        &request.interest_cost,
        &request.actuarial_gain_loss,
        &request.past_service_cost,
    ])
    .minus(&request.benefits_paid);

    let actual_return = request
        .actual_return
        .as_ref()
        .unwrap_or(&request.expected_return);
    let plan_assets_end = request
        .plan_assets_beginning
        .plus(&request.contributions)
        .plus(actual_return)
        .minus(&request.benefits_paid_from_assets);

    let funded = plan_assets_end.minus(&dbo_end);
    let net_liability = funded.negate().max_zero();
    let net_interest = request.interest_cost.minus(&request.expected_return);
    let remeasurements = request
        .actuarial_gain_loss
        .minus(actual_return)
        .plus(&request.expected_return);
    let total_expense = request
        .service_cost
        .plus(&net_interest)
        .plus(&request.past_service_cost);

    PensionResult {
        balance_sheet_entry: json!({
            "defined_benefit_asset": shown(&funded.max_zero()),
            "defined_benefit_liability": shown(&net_liability),
        }),
        company_id: request.company_id.clone(),
        plan_name: request.plan_name.clone(),
        fiscal_year: request.fiscal_year,
        dbo_end,
        plan_assets_end,
        funded_position: funded,
        net_defined_benefit_liability: net_liability,
        current_service_cost: request.service_cost.clone(),
        interest_cost: request.interest_cost.clone(),
        net_interest,
        remeasurements,
        total_pension_expense: total_expense,
        oci_actuarial_gain_loss: request.actuarial_gain_loss.clone(),
        actual_return_missing: request.actual_return.is_none(),
    }
}
