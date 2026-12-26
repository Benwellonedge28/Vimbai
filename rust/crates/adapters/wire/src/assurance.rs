//! The assurance, group, performance and risk libraries behind one JSON door.
//!
//! Each function takes the payload the Python service receives and returns the
//! payload its response model would serialise. No arithmetic lives here: the
//! request is turned into library types, the library does the work, and the
//! result is serialised back. That keeps the numbers identical to the Rust tests.

use serde::Deserialize;

use vimbai_advisory::audit::controls_from_json;
use vimbai_common::Money;
use vimbai_group_accounting::buyout::{self, BuyoutRequest, RemainingPartner};
use vimbai_group_accounting::combination::{self, AcquisitionRequest, IdentifiableAsset};
use vimbai_group_accounting::consolidation;
use vimbai_group_accounting::impairment::{self, Cgu, ImpairmentRequest, TestMethod};
use vimbai_group_accounting::partnership::{self, Partner, PartnershipRequest};
use vimbai_group_accounting::pension::{self, PensionRequest};
use vimbai_performance_measures::controls;
use vimbai_performance_measures::fx;
use vimbai_performance_measures::inventory;
use vimbai_performance_measures::profit;
use vimbai_performance_measures::realizable;
use vimbai_performance_measures::scorecard;
use vimbai_tax_reporting::credit::{self, ClaimRequest, Expenditure};
use vimbai_tax_reporting::grants::{self, GrantRecognition, GrantRequest, GrantType};
use vimbai_tax_reporting::group::{self, GroupTaxRequest, Subsidiary};
use vimbai_tax_reporting::provision::{self, ProvisionRequest, TemporaryDifference};
use vimbai_tax_reporting::risk::{self, TaxRiskItem};
use vimbai_tax_reporting::vat::{self, VatReturnRequest, VatTransaction};
use vimbai_tax_reporting::xbrl::{self, FinancialConcept, XbrlRequest};

#[derive(Debug, Clone, Deserialize)]
pub struct ExpenditureDto {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub description: String,
    pub amount: Money,
    #[serde(default)]
    pub qualifies: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreditDto {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(default)]
    pub expenditures: Vec<ExpenditureDto>,
    /// The service let a caller override the statutory rates, so the seam must too.
    #[serde(default)]
    pub credit_rate: Option<Money>,
    #[serde(default)]
    pub alternative_rate: Option<Money>,
}

pub fn credit_json(payload: &str) -> Result<String, String> {
    let dto: CreditDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let mut request = ClaimRequest::new(
        &dto.company_id,
        dto.fiscal_year,
        dto.expenditures
            .iter()
            .map(|e| Expenditure {
                category: e.category.clone(),
                description: e.description.clone(),
                amount: e.amount.clone(),
                qualifies: e.qualifies,
            })
            .collect(),
    );
    if let Some(rate) = dto.credit_rate {
        request.credit_rate = rate;
    }
    if let Some(rate) = dto.alternative_rate {
        request.alternative_rate = rate;
    }
    serde_json::to_string(&credit::calculate(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubsidiaryDto {
    pub entity_id: String,
    #[serde(default)]
    pub entity_name: String,
    #[serde(default)]
    pub jurisdiction: String,
    pub pre_tax_income: Money,
    #[serde(default)]
    pub tax_paid: Money,
    pub tax_rate: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GroupTaxDto {
    pub group_id: String,
    pub fiscal_year: i32,
    pub group_tax_rate: Money,
    #[serde(default)]
    pub intercompany_eliminations: Money,
    #[serde(default)]
    pub subsidiaries: Vec<SubsidiaryDto>,
}

pub fn group_tax_json(payload: &str) -> Result<String, String> {
    let dto: GroupTaxDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = GroupTaxRequest {
        group_id: dto.group_id,
        fiscal_year: dto.fiscal_year,
        group_tax_rate: dto.group_tax_rate,
        intercompany_eliminations: dto.intercompany_eliminations,
        subsidiaries: dto
            .subsidiaries
            .iter()
            .map(|s| Subsidiary {
                entity_id: s.entity_id.clone(),
                entity_name: s.entity_name.clone(),
                jurisdiction: s.jurisdiction.clone(),
                pre_tax_income: s.pre_tax_income.clone(),
                tax_paid: s.tax_paid.clone(),
                tax_rate: s.tax_rate.clone(),
                loss_carryforward: Money::zero(),
            })
            .collect(),
    };
    serde_json::to_string(&group::consolidate(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct VatTransactionDto {
    #[serde(default)]
    pub description: String,
    pub amount: Money,
    pub vat_rate: Money,
    #[serde(default)]
    pub transaction_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VatDto {
    pub company_id: String,
    pub tax_period: String,
    #[serde(default)]
    pub output_transactions: Vec<VatTransactionDto>,
    #[serde(default)]
    pub input_transactions: Vec<VatTransactionDto>,
}

fn vat_lines(lines: &[VatTransactionDto]) -> Vec<VatTransaction> {
    lines
        .iter()
        .map(|t| VatTransaction {
            description: t.description.clone(),
            amount: t.amount.clone(),
            vat_rate: t.vat_rate.clone(),
            transaction_type: t.transaction_type.clone(),
        })
        .collect()
}

pub fn vat_return_json(payload: &str) -> Result<String, String> {
    let dto: VatDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = VatReturnRequest {
        company_id: dto.company_id,
        tax_period: dto.tax_period,
        output_transactions: vat_lines(&dto.output_transactions),
        input_transactions: vat_lines(&dto.input_transactions),
    };
    serde_json::to_string(&vat::prepare(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct DifferenceDto {
    #[serde(default)]
    pub description: String,
    pub book_amount: Money,
    pub tax_amount: Money,
    #[serde(rename = "type", default)]
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProvisionDto {
    pub company_id: String,
    pub fiscal_year: i32,
    pub pre_tax_income: Money,
    pub statutory_rate: Money,
    #[serde(default)]
    pub permanent_differences: Money,
    #[serde(default)]
    pub temp_differences: Vec<DifferenceDto>,
    #[serde(default)]
    pub loss_carryforward: Money,
    #[serde(default)]
    pub valuation_allowance: Money,
}

pub fn tax_provision_json(payload: &str) -> Result<String, String> {
    let dto: ProvisionDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = ProvisionRequest {
        company_id: dto.company_id,
        fiscal_year: dto.fiscal_year,
        pre_tax_income: dto.pre_tax_income,
        statutory_rate: dto.statutory_rate,
        permanent_differences: dto.permanent_differences,
        temp_differences: dto
            .temp_differences
            .iter()
            .map(|d| TemporaryDifference {
                description: d.description.clone(),
                book_amount: d.book_amount.clone(),
                tax_amount: d.tax_amount.clone(),
                r#type: d.kind.clone(),
            })
            .collect(),
        loss_carryforward: dto.loss_carryforward,
        valuation_allowance: dto.valuation_allowance,
    };
    serde_json::to_string(&provision::calculate(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiskItemDto {
    pub risk_id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub risk_type: String,
    pub potential_exposure: Money,
    pub probability: Money,
    #[serde(default)]
    pub jurisdiction: String,
    #[serde(default)]
    pub mitigation_actions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaxRiskDto {
    pub company_id: String,
    #[serde(default)]
    pub assessment_date: String,
    #[serde(default)]
    pub risks: Vec<RiskItemDto>,
}

pub fn tax_risk_json(payload: &str) -> Result<String, String> {
    let dto: TaxRiskDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let risks: Vec<TaxRiskItem> = dto
        .risks
        .iter()
        .map(|r| TaxRiskItem {
            risk_id: r.risk_id.clone(),
            description: r.description.clone(),
            risk_type: r.risk_type.clone(),
            potential_exposure: r.potential_exposure.clone(),
            probability: r.probability.clone(),
            jurisdiction: r.jurisdiction.clone(),
            mitigation_actions: r.mitigation_actions.clone(),
        })
        .collect();
    serde_json::to_string(&risk::assess(&dto.company_id, &dto.assessment_date, &risks))
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct GrantDto {
    pub company_id: String,
    #[serde(default)]
    pub grant_name: String,
    #[serde(default)]
    pub granting_authority: String,
    pub grant_amount: Money,
    #[serde(default)]
    pub grant_type: String,
    #[serde(default)]
    pub recognition_method: String,
    #[serde(default = "default_life")]
    pub asset_useful_life: i32,
    #[serde(default)]
    pub related_asset_cost: Money,
    #[serde(default)]
    pub conditions: Vec<String>,
    #[serde(default = "default_compliance")]
    pub compliance_status: String,
}

fn default_life() -> i32 {
    5
}

fn default_compliance() -> String {
    "compliant".to_string()
}

pub fn grant_json(payload: &str) -> Result<String, String> {
    let dto: GrantDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let grant_type = match dto.grant_type.as_str() {
        "income" => GrantType::Income,
        _ => GrantType::Asset,
    };
    let recognition = match dto.recognition_method.as_str() {
        "deduction_from_asset" => GrantRecognition::DeductionFromAsset,
        _ => GrantRecognition::DeferredIncome,
    };
    let request = GrantRequest {
        company_id: dto.company_id,
        grant_name: dto.grant_name,
        granting_authority: dto.granting_authority,
        grant_amount: dto.grant_amount,
        grant_type,
        recognition_method: recognition,
        asset_useful_life: dto.asset_useful_life,
        related_asset_cost: dto.related_asset_cost,
        conditions: dto.conditions,
        compliance_status: dto.compliance_status,
    };
    serde_json::to_string(&grants::recognize(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConceptDto {
    pub concept: String,
    pub value: Money,
    #[serde(default = "default_context")]
    pub context_ref: String,
    #[serde(default = "default_unit")]
    pub unit_ref: String,
    #[serde(default = "default_decimals")]
    pub decimals: i32,
}

fn default_context() -> String {
    "current_year".to_string()
}

fn default_unit() -> String {
    "USD".to_string()
}

fn default_decimals() -> i32 {
    -2
}

#[derive(Debug, Clone, Deserialize)]
pub struct XbrlDto {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(default)]
    pub entity_name: String,
    #[serde(default)]
    pub entity_identifier: String,
    #[serde(default = "default_taxonomy")]
    pub taxonomy: String,
    #[serde(default)]
    pub concepts: Vec<ConceptDto>,
}

fn default_taxonomy() -> String {
    "ifrs-full".to_string()
}

pub fn xbrl_json(payload: &str, generated_at: &str) -> Result<String, String> {
    let dto: XbrlDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = XbrlRequest {
        company_id: dto.company_id,
        fiscal_year: dto.fiscal_year,
        entity_name: dto.entity_name,
        entity_identifier: dto.entity_identifier,
        taxonomy: dto.taxonomy,
        concepts: dto
            .concepts
            .iter()
            .map(|c| FinancialConcept {
                concept: c.concept.clone(),
                value: c.value.clone(),
                context_ref: c.context_ref.clone(),
                unit_ref: c.unit_ref.clone(),
                decimals: c.decimals,
            })
            .collect(),
    };
    serde_json::to_string(&xbrl::generate(&request, generated_at)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct PartnerDto {
    pub partner_id: String,
    #[serde(default)]
    pub name: String,
    pub capital_contribution: Money,
    pub profit_share_pct: Money,
    #[serde(default)]
    pub salary: Money,
    /// This partner's own rate, when it differs from the one for everybody.
    pub interest_on_capital_rate: Option<Money>,
    #[serde(default)]
    pub drawings: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PartnershipDto {
    pub company_id: String,
    #[serde(default)]
    pub period: String,
    pub net_profit: Money,
    pub interest_rate_on_capital: Option<Money>,
    #[serde(default)]
    pub partners: Vec<PartnerDto>,
}

pub fn partnership_allocation_json(payload: &str) -> Result<String, String> {
    let dto: PartnershipDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let everybody = &dto.interest_rate_on_capital;
    let rate_of = |partner: &PartnerDto| {
        partner
            .interest_on_capital_rate
            .as_ref()
            .or(everybody.as_ref())
            .cloned()
            .ok_or("interest_rate_on_capital is needed: send 0 when none was agreed")
    };
    let request = PartnershipRequest {
        company_id: dto.company_id,
        period: dto.period,
        net_profit: dto.net_profit,
        partners: dto
            .partners
            .iter()
            .map(|p| {
                Ok(Partner {
                    partner_id: p.partner_id.clone(),
                    name: p.name.clone(),
                    capital_contribution: p.capital_contribution.clone(),
                    profit_share_pct: p.profit_share_pct.clone(),
                    salary: p.salary.clone(),
                    interest_on_capital_rate: rate_of(p)?,
                    drawings: p.drawings.clone(),
                })
            })
            .collect::<Result<_, String>>()?,
    };
    serde_json::to_string(&partnership::allocate(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemainingPartnerDto {
    pub partner_id: String,
    #[serde(default)]
    pub name: String,
    pub share_pct: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuyoutDto {
    pub company_id: String,
    #[serde(default)]
    pub outgoing_partner_id: String,
    #[serde(default)]
    pub outgoing_partner_name: String,
    pub capital_balance: Money,
    #[serde(default)]
    pub share_of_goodwill: Money,
    #[serde(default)]
    pub share_of_reserves: Money,
    #[serde(default)]
    pub loan_to_partner: Money,
    pub agreed_payment: Money,
    #[serde(default)]
    pub remaining_partners: Vec<RemainingPartnerDto>,
}

pub fn partner_buyout_json(payload: &str) -> Result<String, String> {
    let dto: BuyoutDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = BuyoutRequest {
        company_id: dto.company_id,
        outgoing_partner_id: dto.outgoing_partner_id,
        outgoing_partner_name: dto.outgoing_partner_name,
        capital_balance: dto.capital_balance,
        share_of_goodwill: dto.share_of_goodwill,
        share_of_reserves: dto.share_of_reserves,
        loan_to_partner: dto.loan_to_partner,
        agreed_payment: dto.agreed_payment,
        remaining_partners: dto
            .remaining_partners
            .iter()
            .map(|p| RemainingPartner {
                partner_id: p.partner_id.clone(),
                name: p.name.clone(),
                share_pct: p.share_pct.clone(),
            })
            .collect(),
    };
    serde_json::to_string(&buyout::settle(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct GoodwillPartnerDto {
    pub partner_id: String,
    #[serde(default)]
    pub name: String,
    pub capital: Money,
    pub share_pct: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PartnershipGoodwillDto {
    pub company_id: String,
    pub avg_profit: Money,
    /// The years of extra profit to pay for, and the normal yearly return on capital. Neither is filled in.
    pub years: Money,
    pub rate: Money,
    #[serde(default)]
    pub partners: Vec<GoodwillPartnerDto>,
}

pub fn partnership_goodwill_json(payload: &str) -> Result<String, String> {
    let dto: PartnershipGoodwillDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = buyout::GoodwillRequest {
        company_id: dto.company_id,
        avg_profit: dto.avg_profit,
        years: dto.years,
        rate: dto.rate,
        partners: dto
            .partners
            .iter()
            .map(|p| RemainingPartner {
                partner_id: p.partner_id.clone(),
                name: p.name.clone(),
                share_pct: p.share_pct.clone(),
            })
            .collect(),
        capitals: dto.partners.iter().map(|p| p.capital.clone()).collect(),
    };
    serde_json::to_string(&buyout::goodwill(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetDto {
    #[serde(default)]
    pub name: String,
    pub fair_value: Money,
    #[serde(rename = "type", default)]
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AcquisitionDto {
    pub company_id: String,
    #[serde(default)]
    pub acquirer: String,
    #[serde(default)]
    pub acquiree: String,
    pub purchase_price: Money,
    #[serde(default = "default_true")]
    pub goodwill_recognized: bool,
    #[serde(default)]
    pub identifiable_assets: Vec<AssetDto>,
    #[serde(default)]
    pub contingent_consideration: Money,
    #[serde(default)]
    pub acquisition_costs: Money,
    #[serde(default)]
    pub non_controlling_interest: Money,
}

fn default_true() -> bool {
    true
}

pub fn acquisition_json(payload: &str) -> Result<String, String> {
    let dto: AcquisitionDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = AcquisitionRequest {
        company_id: dto.company_id,
        acquirer: dto.acquirer,
        acquiree: dto.acquiree,
        purchase_price: dto.purchase_price,
        goodwill_recognized: dto.goodwill_recognized,
        identifiable_assets: dto
            .identifiable_assets
            .iter()
            .map(|a| IdentifiableAsset {
                name: a.name.clone(),
                fair_value: a.fair_value.clone(),
                r#type: a.kind.clone(),
            })
            .collect(),
        contingent_consideration: dto.contingent_consideration,
        acquisition_costs: dto.acquisition_costs,
        non_controlling_interest: dto.non_controlling_interest,
    };
    serde_json::to_string(&combination::acquire(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct CguDto {
    #[serde(default)]
    pub cgu_id: String,
    #[serde(default)]
    pub name: String,
    pub carrying_value: Money,
    #[serde(default)]
    pub goodwill_allocated: Money,
    #[serde(default)]
    pub fair_value: Money,
    #[serde(default)]
    pub value_in_use: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImpairmentDto {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(default = "default_test")]
    pub test_method: String,
    pub cgu: CguDto,
}

fn default_test() -> String {
    "higher_of".to_string()
}

pub fn goodwill_impairment_json(payload: &str) -> Result<String, String> {
    let dto: ImpairmentDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = ImpairmentRequest {
        company_id: dto.company_id,
        fiscal_year: dto.fiscal_year,
        test_method: TestMethod::parse(&dto.test_method),
        cgu: Cgu {
            cgu_id: dto.cgu.cgu_id,
            name: dto.cgu.name,
            carrying_value: dto.cgu.carrying_value,
            goodwill_allocated: dto.cgu.goodwill_allocated,
            fair_value: dto.cgu.fair_value,
            value_in_use: dto.cgu.value_in_use,
        },
    };
    serde_json::to_string(&impairment::test(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct PensionDto {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(default)]
    pub plan_name: String,
    pub obligation_beginning: Money,
    #[serde(default)]
    pub service_cost: Money,
    #[serde(default)]
    pub interest_cost: Money,
    #[serde(default)]
    pub benefits_paid: Money,
    #[serde(default)]
    pub actuarial_gain_loss: Money,
    #[serde(default)]
    pub past_service_cost: Money,
    pub plan_assets_beginning: Money,
    #[serde(default)]
    pub contributions: Money,
    #[serde(default)]
    pub expected_return: Money,
    pub actual_return: Option<Money>,
    #[serde(default)]
    pub benefits_paid_from_assets: Money,
}

pub fn pension_json(payload: &str) -> Result<String, String> {
    let dto: PensionDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = PensionRequest {
        company_id: dto.company_id,
        fiscal_year: dto.fiscal_year,
        plan_name: dto.plan_name,
        obligation_beginning: dto.obligation_beginning,
        service_cost: dto.service_cost,
        interest_cost: dto.interest_cost,
        benefits_paid: dto.benefits_paid,
        actuarial_gain_loss: dto.actuarial_gain_loss,
        past_service_cost: dto.past_service_cost,
        plan_assets_beginning: dto.plan_assets_beginning,
        contributions: dto.contributions,
        expected_return: dto.expected_return,
        actual_return: dto.actual_return,
        benefits_paid_from_assets: dto.benefits_paid_from_assets,
    };
    serde_json::to_string(&pension::calculate(&request)).map_err(|e| e.to_string())
}

pub fn consolidation_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = consolidation::consolidate_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

// ---- performance measures ----

#[derive(Debug, Clone, Deserialize)]
pub struct KpiDto {
    pub name: String,
    #[serde(default = "default_financial")]
    pub perspective: String,
    pub target: Money,
    pub actual: Money,
    #[serde(default = "one")]
    pub weight: Money,
    #[serde(default)]
    pub unit: String,
}

fn default_financial() -> String {
    "financial".to_string()
}

fn one() -> Money {
    Money::from_i64(1)
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScorecardDto {
    pub company_id: String,
    #[serde(default)]
    pub period: String,
    #[serde(default)]
    pub kpis: Vec<KpiDto>,
}

pub fn scorecard_json(payload: &str) -> Result<String, String> {
    let dto: ScorecardDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = scorecard::ScorecardRequest {
        company_id: dto.company_id,
        period: dto.period,
        kpis: dto
            .kpis
            .iter()
            .map(|k| scorecard::Kpi {
                name: k.name.clone(),
                perspective: k.perspective.clone(),
                target: k.target.clone(),
                actual: k.actual.clone(),
                weight: k.weight.clone(),
                unit: k.unit.clone(),
            })
            .collect(),
    };
    serde_json::to_string(&scorecard::score(&request)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ControlDto {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub control_type: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub process: String,
    #[serde(default = "default_sample")]
    pub test_sample_size: i64,
    #[serde(default)]
    pub exceptions_found: i64,
    #[serde(default)]
    pub last_tested: String,
}

fn default_sample() -> i64 {
    25
}

#[derive(Debug, Clone, Deserialize)]
pub struct ControlsDto {
    pub company_id: String,
    pub fiscal_year: i32,
    #[serde(default)]
    pub controls: Vec<ControlDto>,
}

pub fn controls_json(payload: &str) -> Result<String, String> {
    let dto: ControlsDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = controls::TestingRequest {
        company_id: dto.company_id,
        fiscal_year: dto.fiscal_year,
        controls: dto
            .controls
            .iter()
            .map(|c| controls::Control {
                id: c.id.clone(),
                name: c.name.clone(),
                control_type: c.control_type.clone(),
                description: c.description.clone(),
                process: c.process.clone(),
                test_sample_size: c.test_sample_size,
                exceptions_found: c.exceptions_found,
                last_tested: c.last_tested.clone(),
                remediation_needed: c.exceptions_found > 0,
            })
            .collect(),
    };
    serde_json::to_string(&controls::test(&request)).map_err(|e| e.to_string())
}

pub fn profit_json(payload: &str) -> Result<String, String> {
    let dto: ProfitDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    serde_json::to_string(&profit::calculate(dto.revenue, dto.total_costs))
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfitDto {
    pub revenue: Money,
    pub total_costs: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PurchaseDto {
    pub date: String,
    pub quantity: i64,
    pub unit_cost: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaleDto {
    pub date: String,
    pub quantity: i64,
    pub unit_price: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InventoryDto {
    pub company_id: String,
    #[serde(default = "default_fifo")]
    pub method: String,
    #[serde(default)]
    pub purchases: Vec<PurchaseDto>,
    #[serde(default)]
    pub sales: Vec<SaleDto>,
    #[serde(default)]
    pub opening_inventory: Money,
    #[serde(default)]
    pub opening_qty: i64,
}

fn default_fifo() -> String {
    "fifo".to_string()
}

pub fn inventory_json(payload: &str) -> Result<String, String> {
    let dto: InventoryDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = inventory::ValuationRequest {
        company_id: dto.company_id,
        method: inventory::ValuationMethod::parse(&dto.method),
        purchases: dto
            .purchases
            .iter()
            .map(|p| inventory::PurchaseRecord {
                date: p.date.clone(),
                quantity: p.quantity,
                unit_cost: p.unit_cost.clone(),
            })
            .collect(),
        sales: dto
            .sales
            .iter()
            .map(|s| inventory::SaleRecord {
                date: s.date.clone(),
                quantity: s.quantity,
                unit_price: s.unit_price.clone(),
            })
            .collect(),
        opening_inventory: dto.opening_inventory,
        opening_qty: dto.opening_qty,
    };
    serde_json::to_string(&inventory::calculate(&request)).map_err(|e| e.to_string())
}

pub fn nrv_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = realizable::net_realizable_value_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

/// The service accepted the first two fields in either spelling, because the
/// endpoint's parameters were named `selling_Price` and `Completion_Cost`.
#[derive(Debug, Clone, Deserialize)]
pub struct NrvDto {
    #[serde(default)]
    pub selling_price: Option<Money>,
    #[serde(default, rename = "selling_Price")]
    pub selling_price_upper: Option<Money>,
    #[serde(default)]
    pub completion_cost: Option<Money>,
    #[serde(default, rename = "Completion_Cost")]
    pub completion_cost_upper: Option<Money>,
    #[serde(default)]
    pub selling_cost: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScrapDto {
    pub original_cost: Money,
    pub accumulated_depreciation: Money,
    #[serde(default)]
    pub disposal_cost: Money,
    #[serde(default)]
    pub proceeds_from_sale: Money,
}

pub fn scrap_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = realizable::scrap_value_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResidualDto {
    pub original_cost: Money,
    pub depreciation_rate: Money,
    pub useful_life_years: i32,
}

pub fn residual_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = realizable::residual_value_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

pub fn nrv_inventory_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = realizable::inventory_nrv_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

pub fn nrv_compare_json(payload: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = realizable::compare_cost_nrv_from_json(&value)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConversionDto {
    pub from_currency: String,
    pub to_currency: String,
    pub amount: Money,
    #[serde(default)]
    pub rate: Money,
    #[serde(default)]
    pub rate_date: String,
}

pub fn fx_convert_json(payload: &str, today: &str) -> Result<String, String> {
    let dto: ConversionDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = fx::ConversionRequest {
        from_currency: dto.from_currency,
        to_currency: dto.to_currency,
        amount: dto.amount,
        rate: dto.rate,
        rate_date: dto.rate_date,
    };
    serde_json::to_string(&fx::convert(&request, today).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct HedgeDto {
    pub company_id: String,
    pub currency: String,
    pub exposure_amount: Money,
    #[serde(default = "one")]
    pub hedge_ratio: Money,
    #[serde(default)]
    pub spot_rate: Money,
    #[serde(default)]
    pub forward_rate: Money,
}

pub fn fx_hedge_json(payload: &str) -> Result<String, String> {
    let dto: HedgeDto = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let request = fx::HedgeRequest {
        company_id: dto.company_id,
        currency: dto.currency,
        exposure_amount: dto.exposure_amount,
        hedge_ratio: dto.hedge_ratio,
        spot_rate: dto.spot_rate,
        forward_rate: dto.forward_rate,
    };
    serde_json::to_string(&fx::hedge(&request).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

// ---- market and credit risk ----

fn answered(
    payload: &str,
    by: fn(&serde_json::Value) -> Result<serde_json::Value, String>,
) -> Result<String, String> {
    let payload = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    by(&payload).map(|answer| answer.to_string())
}

pub fn options_price_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::options::pricing_from_json)
}

pub fn var_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::var::calculate_from_json)
}

pub fn credit_risk_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::credit::analyze_from_json)
}

pub fn pd_historical_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::credit::historical_pd_from_json)
}

pub fn fraud_risk_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::fraud::assess_from_json)
}

pub fn distress_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::distress::predict_from_json)
}

pub fn regulatory_ratio_json(payload: &str) -> Result<String, String> {
    answered(payload, vimbai_market_risk::regulatory::calculate_from_json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn value(out: String) -> Value {
        serde_json::from_str(&out).expect("seam output is JSON")
    }

    #[test]
    fn credit_matches_the_service_figures() {
        let payload = r#"{
            "company_id": "co",
            "fiscal_year": 2026,
            "expenditures": [
                {"category": "wages", "description": "engineers", "amount": 120000, "qualifies": true},
                {"category": "supplies", "description": "lab", "amount": 30000.5, "qualifies": true},
                {"category": "overhead", "description": "rent", "amount": 20000, "qualifies": false}
            ]
        }"#;
        let out = value(credit_json(payload).unwrap());
        assert_eq!(out["credit_regular"], "22500.08");
        assert_eq!(out["credit_alternative"], "30000.10");
        assert_eq!(out["recommended_method"], "alternative_simplified");
    }

    #[test]
    fn vat_matches_the_service_figures() {
        let payload = r#"{
            "company_id": "co",
            "tax_period": "2026-Q1",
            "output_transactions": [
                {"description": "sales", "amount": 100000, "vat_rate": 0.15, "transaction_type": "standard"},
                {"description": "health", "amount": 10000, "vat_rate": 0.15, "transaction_type": "exempt"}
            ],
            "input_transactions": [
                {"description": "stock", "amount": 60000, "vat_rate": 0.15, "transaction_type": "standard"}
            ]
        }"#;
        let out = value(vat_return_json(payload).unwrap());
        assert_eq!(out["total_output_vat"], "16500.00");
        assert_eq!(out["net_vat_payable"], "7500.00");
        assert_eq!(out["vat_due_to_authority"], "7500.00");
    }

    #[test]
    fn a_partnership_allocation_round_trips() {
        let payload = r#"{
            "company_id": "co",
            "period": "2026",
            "net_profit": 300000,
            "interest_rate_on_capital": 0.05,
            "partners": [
                {"partner_id": "p1", "name": "A", "capital_contribution": 200000,
                 "profit_share_pct": 60, "salary": 40000, "interest_on_capital_rate": 0.05,
                 "drawings": 30000}
            ]
        }"#;
        let out = value(partnership_allocation_json(payload).unwrap());
        assert_eq!(out["residual_profit"], "250000.00");
        assert_eq!(out["partner_accounts"][0]["closing_capital"], "370000.00");
    }

    #[test]
    fn a_partnership_rate_nobody_agreed_is_asked_for() {
        let partner =
            r#"{"partner_id": "p1", "capital_contribution": 1000, "profit_share_pct": 100}"#;
        let payload =
            format!(r#"{{"company_id": "co", "net_profit": 100, "partners": [{partner}]}}"#);
        let error = partnership_allocation_json(&payload).unwrap_err();
        assert!(error.contains("interest_rate_on_capital"), "{error}");
        for (missing, sent) in [("rate", r#""years": 2"#), ("years", r#""rate": 0.1"#)] {
            let payload = format!(r#"{{"company_id": "co", "avg_profit": 100, {sent}}}"#);
            let error = partnership_goodwill_json(&payload).unwrap_err();
            assert!(error.contains(missing), "{error}");
        }
    }

    #[test]
    fn consolidation_no_longer_invents_a_cash_flow() {
        let payload = r#"{
            "parent_company_id": "P",
            "period": "2026",
            "parent_revenue": 10000000,
            "parent_profit": 1500000,
            "parent_assets": 50000000,
            "parent_liabilities": 30000000,
            "subsidiaries": [
                {"subsidiary_id": "s1", "name": "S1", "ownership_percentage": 100,
                 "revenue": 2000000, "profit": 300000, "assets": 5000000, "liabilities": 2500000,
                 "goodwill": 100000}
            ],
            "intercompany_transactions": [
                {"description": "group sales", "transaction_type": "sale", "amount": 200000}
            ]
        }"#;
        let out = value(consolidation_json(payload).unwrap());
        assert_eq!(
            out["consolidated_revenue"]["consolidated_revenue"],
            "11800000.00"
        );
        assert_eq!(
            out["consolidated_profit"]["attributable_to_parent"],
            "1800000.00"
        );
        assert!(out.get("consolidated_cash_flow").is_none());
    }
}

#[cfg(test)]
mod risk_tests {
    use super::*;
    use serde_json::Value;

    fn value(out: String) -> Value {
        serde_json::from_str(&out).expect("seam output is JSON")
    }

    #[test]
    fn scorecard_and_controls_answer() {
        let payload = r#"{"company_id":"co","period":"2026-Q1","kpis":[
            {"name":"Revenue growth","perspective":"financial","target":1000000,"actual":800000,"weight":2},
            {"name":"NPS","perspective":"customer","target":50,"actual":30}]}"#;
        let out = value(scorecard_json(payload).unwrap());
        // one area at 80% and one at 60%; the two without targets do not count
        assert_eq!(out["financial_score"], "80.0");
        assert_eq!(out["customer_score"], "60.0");
        assert_eq!(out["overall_score"], "70.0");

        let controls = r#"{"company_id":"co","fiscal_year":2026,"controls":[
            {"id":"c1","name":"Bank rec","test_sample_size":40,"exceptions_found":0},
            {"id":"c3","name":"Segregation","test_sample_size":40,"exceptions_found":4}]}"#;
        let out = value(controls_json(controls).unwrap());
        assert_eq!(out["deficient_controls"], 1);
        assert_eq!(
            out["control_details"][1]["deficiency_level"],
            "significant_deficiency"
        );
    }

    #[test]
    fn fx_and_inventory_match_the_service() {
        let payload = r#"{"from_currency":"USD","to_currency":"ZAR","amount":1000,"rate":"18.5"}"#;
        let out = value(fx_convert_json(payload, "2026-11-03").unwrap());
        assert_eq!(out["converted_amount"], "18500.00");
        assert_eq!(out["rate_date"], "2026-11-03");
        let without = r#"{"from_currency":"USD","to_currency":"ZAR","amount":1000}"#;
        assert!(fx_convert_json(without, "2026-11-03").is_err());

        let inventory = r#"{"company_id":"co","method":"lifo","opening_inventory":5000,"opening_qty":50,
            "purchases":[{"date":"2026-02-01","quantity":100,"unit_cost":110},
                         {"date":"2026-01-15","quantity":100,"unit_cost":100}],
            "sales":[{"date":"2026-03-01","quantity":120,"unit_price":200}]}"#;
        let out = value(inventory_json(inventory).unwrap());
        assert_eq!(out["cost_of_goods_sold"], "13000.00");
        assert_eq!(out["ending_inventory"], "13000.00");
    }

    #[test]
    fn options_and_var_match_the_service() {
        let payload = r#"{"company_id":"co","options":[
            {"option_type":"call","strike_price":100,"spot_price":100,"time_to_expiry":1,
             "volatility":0.2,"risk_free_rate":0.05,"notional":1000},
            {"option_type":"put","strike_price":90,"spot_price":100,"time_to_expiry":0.5,
             "volatility":0.25,"risk_free_rate":0.05,"notional":500}]}"#;
        let out = value(options_price_json(payload).unwrap());
        assert_eq!(out["option_valuations"][0]["premium"], "10.4506");
        assert_eq!(out["greeks_summary"]["delta"], "534.6039");

        let var_payload = r#"{"company_id":"co","portfolio_name":"Book","holding_period_days":10,
            "positions":[{"instrument":"equity","exposure":1000000,"volatility":0.2},
                         {"instrument":"bond","exposure":500000,"volatility":0.08}]}"#;
        let out = value(var_json(var_payload).unwrap());
        assert_eq!(out["var_95"], "1248467.22");
        assert_eq!(out["risk_level"], "high");
    }

    #[test]
    fn credit_risk_answers_for_a_borrower_that_used_to_be_a_500() {
        // The Python endpoint raised a validation error on this payload because
        // PDCalculation declared rating_grade as a string and was handed an int.
        let payload = r#"{
            "borrower":{"borrower_id":"b1","borrower_name":"Acme","facility_type":"term_loan",
                "total_exposure":1000000,"current_exposure":1000000,"collateral_value":400000,
                "guarantee_value":100000},
            "financials":{"debt_to_equity":0.8,"interest_coverage":6.0,"current_ratio":2.5,
                "free_cash_flow":300000},
            "qualitative":{"industry_outlook":"positive","management_quality":"good",
                "market_position":"leader"}
        }"#;
        let out = value(credit_risk_json(payload).unwrap());
        // perfect financials plus positive/good/leader qualitative: composite 95.5
        assert_eq!(out["credit_rating"], "AAA");
        assert_eq!(out["rating_grade"], 1);
        assert_eq!(out["pd_calculations"]["rating_grade"], 1);
        assert_eq!(out["lgd_calculations"]["recovery_rate"], "0.5000");
    }

    #[test]
    fn distress_and_regulatory_match_the_service() {
        let payload = r#"{"company":{"company_id":"co","company_name":"C","industry":"manufacturing",
            "working_capital":200000,"total_assets":1000000,"ebit":120000,"total_equity":400000,
            "total_liabilities":600000,"revenue":1500000,"retained_earnings":150000}}"#;
        let out = value(distress_json(payload).unwrap());
        assert_eq!(out["z_score"], "2.75");
        assert_eq!(out["zone"], "GREY");

        let regulatory = r#"{"company_id":"co","regulator_type":"bank","cet1_capital":900000,"tier1_capital":900000,
            "tier2_capital":200000,"risk_weighted_assets":10000000,"total_capital":1100000,
            "total_assets":20000000,"liquid_assets":3000000,"net_loan":2500000}"#;
        let out = value(regulatory_ratio_json(regulatory).unwrap());
        assert_eq!(out["overall_compliance"], "compliant");
        assert_eq!(out["capital_ratios"][0]["actual_value"], "0.0900");
    }
}

/// internal-control-evaluation-service `/evaluate`: the whole payload in, the whole
/// answer out. A control is ineffective the moment any deficiency is recorded, and
/// the engagement is effective only with no material weakness and no significant
/// deficiency.
pub fn control_evaluation_json(payload: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = controls_from_json(&request)?;
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

/// payment-optimization-service `/optimize`.
pub fn payment_optimization_json(payload: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = vimbai_treasury_fx::payment_optimization::evaluate(&request)?;
    // the library keeps amounts as text; this service already publishes floats
    let legacy = crate::floats_from_strings(&answer);
    serde_json::to_string(&legacy).map_err(|e| e.to_string())
}

/// substantive-testing-service `/test`.
pub fn substantive_testing_json(payload: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = vimbai_advisory::substantive_testing::evaluate(&request)?;
    let legacy = crate::floats_from_strings(&answer);
    serde_json::to_string(&legacy).map_err(|e| e.to_string())
}

/// divestiture-service `/dispose`.
pub fn divestiture_json(payload: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = vimbai_group_accounting::divestiture::evaluate(&request)?;
    let legacy = crate::floats_from_strings(&answer);
    serde_json::to_string(&legacy).map_err(|e| e.to_string())
}

/// capital-expenditure-budget-service `/prepare`.
pub fn capex_budget_json(payload: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    let answer = vimbai_budgeting::capex::prepare_from_json(&request)?;
    // budget_year is numeric-looking text and must stay text
    let legacy = crate::floats_from_strings_except(&answer, &["budget_year"]);
    serde_json::to_string(&legacy).map_err(|e| e.to_string())
}
