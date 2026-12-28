//! Government grants: recognition, amortisation, and the entries to post.

use serde::Serialize;

use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantType {
    Asset,
    Income,
}

impl GrantType {
    pub fn value(self) -> &'static str {
        match self {
            GrantType::Asset => "asset",
            GrantType::Income => "income",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantRecognition {
    DeferredIncome,
    DeductionFromAsset,
}

impl GrantRecognition {
    pub fn value(self) -> &'static str {
        match self {
            GrantRecognition::DeferredIncome => "deferred_income",
            GrantRecognition::DeductionFromAsset => "deduction_from_asset",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GrantRequest {
    pub company_id: String,
    pub grant_name: String,
    pub granting_authority: String,
    pub grant_amount: Money,
    pub grant_type: GrantType,
    pub recognition_method: GrantRecognition,
    pub asset_useful_life: i32,
    pub related_asset_cost: Money,
    pub conditions: Vec<String>,
    pub compliance_status: String,
}

impl GrantRequest {
    pub fn new(
        company_id: &str,
        grant_name: &str,
        grant_amount: Money,
        grant_type: GrantType,
    ) -> GrantRequest {
        GrantRequest {
            company_id: company_id.to_string(),
            grant_name: grant_name.to_string(),
            granting_authority: String::new(),
            grant_amount,
            grant_type,
            recognition_method: GrantRecognition::DeferredIncome,
            asset_useful_life: 5,
            related_asset_cost: Money::zero(),
            conditions: Vec::new(),
            compliance_status: "compliant".to_string(),
        }
    }

    pub fn from_authority(mut self, authority: &str) -> GrantRequest {
        self.granting_authority = authority.to_string();
        self
    }

    pub fn over_life(mut self, years: i32) -> GrantRequest {
        self.asset_useful_life = years;
        self
    }

    pub fn against_asset(mut self, cost: Money) -> GrantRequest {
        self.related_asset_cost = cost;
        self
    }

    pub fn on_conditions(mut self, conditions: &[&str]) -> GrantRequest {
        self.conditions = conditions.iter().map(|c| c.to_string()).collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GrantResult {
    pub company_id: String,
    pub grant_name: String,
    pub granting_authority: String,
    #[serde(serialize_with = "two_places")]
    pub grant_amount: Money,
    pub grant_type: String,
    pub recognition_method: String,
    #[serde(serialize_with = "two_places")]
    pub annual_recognition: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_income_balance: Money,
    #[serde(serialize_with = "two_places")]
    pub annual_amortization: Money,
    pub journal_entries: Vec<String>,
    pub disclosure_notes: Vec<String>,
    pub conditions: Vec<String>,
    pub compliance_status: String,
}

/// Recognise a grant in its first year.
///
/// Preserved quirk: an income grant is recognised in full and leaves no deferred
/// balance, yet its disclosure note still says "Recognized over 5 years", because
/// the note reads `asset_useful_life` regardless of grant type. The wording is
/// kept so filed comparatives do not shift.
pub fn recognize(request: &GrantRequest) -> GrantResult {
    let (annual, deferred) = match request.grant_type {
        GrantType::Asset => {
            let annual = if request.asset_useful_life != 0 {
                request
                    .grant_amount
                    .over(&Money::from_i64(i64::from(request.asset_useful_life)))
                    .round(2)
            } else {
                Money::zero()
            };
            let deferred = request.grant_amount.minus(&annual);
            (annual, deferred)
        }
        GrantType::Income => (request.grant_amount.clone(), Money::zero()),
    };

    let conditions_text = if request.conditions.is_empty() {
        "None specified".to_string()
    } else {
        request.conditions.join(", ")
    };

    GrantResult {
        company_id: request.company_id.clone(),
        grant_name: request.grant_name.clone(),
        granting_authority: request.granting_authority.clone(),
        grant_amount: request.grant_amount.clone(),
        grant_type: request.grant_type.value().to_string(),
        recognition_method: request.recognition_method.value().to_string(),
        annual_recognition: annual.clone(),
        deferred_income_balance: deferred,
        annual_amortization: annual,
        journal_entries: vec![
            format!("Dr Bank {}", request.grant_amount.to_fixed(2)),
            format!("Cr Deferred Income {}", request.grant_amount.to_fixed(2)),
        ],
        disclosure_notes: vec![
            format!(
                "Grant received from {}",
                if request.granting_authority.is_empty() {
                    "government authority".to_string()
                } else {
                    request.granting_authority.clone()
                }
            ),
            format!("Recognized over {} years", request.asset_useful_life),
            format!("Conditions: {conditions_text}"),
        ],
        conditions: request.conditions.clone(),
        compliance_status: request.compliance_status.clone(),
    }
}
