//! Group tax: offsets losses inside the group and reports what consolidation saved.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Subsidiary {
    pub entity_id: String,
    pub entity_name: String,
    pub jurisdiction: String,
    pub pre_tax_income: Money,
    pub tax_paid: Money,
    pub tax_rate: Money,
    pub loss_carryforward: Money,
}

impl Subsidiary {
    pub fn new(
        entity_id: &str,
        entity_name: &str,
        jurisdiction: &str,
        pre_tax_income: Money,
        tax_rate: Money,
    ) -> Subsidiary {
        Subsidiary {
            entity_id: entity_id.to_string(),
            entity_name: entity_name.to_string(),
            jurisdiction: jurisdiction.to_string(),
            pre_tax_income,
            tax_paid: Money::zero(),
            tax_rate,
            loss_carryforward: Money::zero(),
        }
    }

    pub fn with_tax_paid(mut self, tax_paid: Money) -> Subsidiary {
        self.tax_paid = tax_paid;
        self
    }

    pub fn with_loss_carryforward(mut self, amount: Money) -> Subsidiary {
        self.loss_carryforward = amount;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupTaxRequest {
    pub group_id: String,
    pub fiscal_year: i32,
    pub subsidiaries: Vec<Subsidiary>,
    pub group_tax_rate: Money,
    pub intercompany_eliminations: Money,
}

impl GroupTaxRequest {
    pub fn new(group_id: &str, fiscal_year: i32, subsidiaries: Vec<Subsidiary>) -> GroupTaxRequest {
        GroupTaxRequest {
            group_id: group_id.to_string(),
            fiscal_year,
            subsidiaries,
            group_tax_rate: Money::from_i64(25).over(&Money::from_i64(100)),
            intercompany_eliminations: Money::zero(),
        }
    }

    pub fn with_group_rate(mut self, rate: Money) -> GroupTaxRequest {
        self.group_tax_rate = rate;
        self
    }

    pub fn with_eliminations(mut self, amount: Money) -> GroupTaxRequest {
        self.intercompany_eliminations = amount;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupTaxResult {
    pub group_id: String,
    pub fiscal_year: i32,
    #[serde(serialize_with = "two_places")]
    pub consolidated_income: Money,
    #[serde(serialize_with = "two_places")]
    pub consolidated_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub total_tax_already_paid: Money,
    #[serde(serialize_with = "two_places")]
    pub net_group_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_savings_from_consolidation: Money,
    pub subsidiary_summary: Vec<Value>,
}

/// Consolidate group tax.
///
/// Preserved quirk, and worth knowing before anyone "fixes" it: the saving is
/// standalone liability minus consolidated tax minus the *unpaid* standalone
/// shortfall, then clamped at zero. For a group that has already paid its
/// standalone tax in full the shortfall is zero and the figure is the real
/// saving; for a group that has paid nothing, the second term cancels the first
/// and no saving is reported, because nothing has been remitted yet.
pub fn consolidate(request: &GroupTaxRequest) -> GroupTaxResult {
    let companies = &request.subsidiaries;
    let total_income = Money::sum(companies.iter().map(|s| &s.pre_tax_income));
    let total_tax_paid = Money::sum(companies.iter().map(|s| &s.tax_paid));

    let consolidated_income = total_income
        .minus(&request.intercompany_eliminations)
        .max_zero();
    let consolidated_tax = consolidated_income.times(&request.group_tax_rate);

    // a company with a loss owes no tax of its own
    let mut standalone_tax = Money::zero();
    let mut unpaid_standalone = Money::zero();
    for company in companies {
        if company.pre_tax_income > Money::zero() {
            let tax = company.pre_tax_income.times(&company.tax_rate);
            unpaid_standalone = unpaid_standalone.plus(&tax).minus(&company.tax_paid);
            standalone_tax = standalone_tax.plus(&tax);
        }
    }
    let savings = standalone_tax
        .minus(&consolidated_tax)
        .minus(&unpaid_standalone)
        .max_zero();

    let subsidiary_summary = request
        .subsidiaries
        .iter()
        .map(|s| {
            json!({
                "entity_id": s.entity_id,
                "name": s.entity_name,
                "jurisdiction": s.jurisdiction,
                "income": s.pre_tax_income.to_fixed(2),
                "tax_paid": s.tax_paid.to_fixed(2),
                "rate": s.tax_rate,
                "loss_carryforward": s.loss_carryforward.to_fixed(2),
            })
        })
        .collect();

    GroupTaxResult {
        group_id: request.group_id.clone(),
        fiscal_year: request.fiscal_year,
        consolidated_income,
        net_group_tax: consolidated_tax.minus(&total_tax_paid).max_zero(),
        consolidated_tax,
        total_tax_already_paid: total_tax_paid,
        tax_savings_from_consolidation: savings,
        subsidiary_summary,
    }
}
