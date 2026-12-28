//! Parity figures captured from the seven Python services on canonical inputs.
//!
//! Each expected value below is the response the service actually produced, so a
//! change in the maths fails here rather than at a client.

use crate::credit::{calculate as credit, ClaimRequest, Expenditure};
use crate::grants::{recognize, GrantRequest, GrantType};
use crate::group::{consolidate, GroupTaxRequest, Subsidiary};
use crate::provision::{calculate as provision, ProvisionRequest, TemporaryDifference};
use crate::risk::{assess, overall_level, RiskLevel, TaxRiskItem};
use crate::vat::{prepare, VatReturnRequest, VatTransaction};
use crate::xbrl::{generate, FinancialConcept, XbrlRequest};
use vimbai_common::Money;

fn m(text: &str) -> Money {
    Money::parse(text).expect("an amount")
}

#[test]
fn r_and_d_credit_matches_the_service() {
    let request = ClaimRequest::new(
        "co",
        2026,
        vec![
            Expenditure::new("wages", m("120000"), true),
            Expenditure::new("supplies", m("30000.5"), true),
            Expenditure::new("overhead", m("20000"), false),
        ],
    );
    let result = credit(&request);
    assert_eq!(result.total_expenditure, m("170000.5"));
    assert_eq!(result.qualifying_expenditure, m("150000.5"));
    assert_eq!(result.non_qualifying, m("20000"));
    assert_eq!(result.credit_regular.round(2), m("22500.08"));
    assert_eq!(result.credit_alternative, m("30000.1"));
    assert_eq!(result.recommended_method, "alternative_simplified");
    // only qualifying lines are broken down, in first-seen order
    let categories: Vec<&String> = result.expenditure_breakdown.keys().collect();
    assert_eq!(categories, vec!["wages", "supplies"]);
    assert_eq!(result.expenditure_breakdown["wages"], "120000.00");
}

#[test]
fn an_equal_rate_recommends_the_alternative_method() {
    // the service's tie-break, preserved: equal credits favour alternative
    let request = ClaimRequest::new("co", 2026, vec![Expenditure::new("wages", m("100"), true)])
        .with_rates(m("0.2"), m("0.2"));
    assert_eq!(
        credit(&request).recommended_method,
        "alternative_simplified"
    );
    let higher = ClaimRequest::new("co", 2026, vec![Expenditure::new("wages", m("100"), true)])
        .with_rates(m("0.3"), m("0.2"));
    assert_eq!(credit(&higher).recommended_method, "regular");
}

#[test]
fn group_tax_matches_the_service_and_offsets_losses() {
    let request = GroupTaxRequest::new(
        "g",
        2026,
        vec![
            Subsidiary::new("a", "A", "ZW", m("400000"), m("0.25")).with_tax_paid(m("100000")),
            Subsidiary::new("b", "B", "ZW", m("-150000"), m("0.25")),
            Subsidiary::new("c", "C", "ZA", m("60000"), m("0.27")).with_tax_paid(m("15000")),
        ],
    )
    .with_eliminations(m("5000"));

    let result = consolidate(&request);
    assert_eq!(result.consolidated_income, m("305000"));
    assert_eq!(result.consolidated_tax, m("76250"));
    assert_eq!(result.total_tax_already_paid, m("115000"));
    assert_eq!(result.net_group_tax, m("0"), "already overpaid");
    assert_eq!(result.tax_savings_from_consolidation, m("38750"));
    assert_eq!(result.subsidiary_summary.len(), 3);
    assert_eq!(result.subsidiary_summary[1]["income"], "-150000.00");
}

#[test]
fn a_group_that_has_paid_nothing_reports_no_saving() {
    // preserved quirk: the unpaid standalone shortfall cancels the standalone
    // liability, so savings stay at zero until tax is actually remitted
    let request = GroupTaxRequest::new(
        "g",
        2026,
        vec![Subsidiary::new("a", "A", "ZW", m("400000"), m("0.25"))],
    );
    assert_eq!(consolidate(&request).tax_savings_from_consolidation, m("0"));
}

#[test]
fn vat_return_matches_the_service() {
    let request = VatReturnRequest::new("co", "2026-Q1")
        .with_outputs(vec![
            VatTransaction::new("sales", m("100000"), "standard"),
            VatTransaction::new("exports", m("40000"), "zero_rated").with_rate(m("0")),
            VatTransaction::new("health", m("10000"), "exempt"),
        ])
        .with_inputs(vec![VatTransaction::new("stock", m("60000"), "standard")]);

    let result = prepare(&request);
    assert_eq!(
        result.total_output_vat,
        m("16500"),
        "the exempt line is taxed at its rate"
    );
    assert_eq!(result.total_input_vat, m("9000"));
    assert_eq!(result.net_vat_payable, m("7500"));
    assert_eq!(result.net_vat_refundable, m("0"));
    assert_eq!(result.standard_rated_sales, m("100000"));
    assert_eq!(result.zero_rated_sales, m("40000"));
    assert_eq!(result.exempt_sales, m("10000"));
    assert_eq!(result.standard_rated_purchases, m("60000"));
    assert_eq!(result.vat_due_to_authority, m("7500"));
}

#[test]
fn a_refundable_period_moves_the_balance_to_the_refund_column() {
    let request = VatReturnRequest::new("co", "2026-Q2")
        .with_outputs(vec![VatTransaction::new("sales", m("10000"), "standard")])
        .with_inputs(vec![VatTransaction::new("plant", m("100000"), "standard")]);
    let result = prepare(&request);
    assert_eq!(result.net_vat_payable, m("0"));
    assert_eq!(result.net_vat_refundable, m("13500"));
    assert_eq!(result.vat_due_to_authority, m("0"));
}

#[test]
fn tax_provision_matches_the_service() {
    let request = ProvisionRequest::new("co", 2026, m("500000"))
        .with_rate(m("0.25"))
        .with_permanent_differences(m("20000"))
        .with_temporary_differences(vec![
            TemporaryDifference::new("accel dep", m("100000"), m("160000"), "taxable"),
            TemporaryDifference::new("provision", m("50000"), m("0"), "deductible"),
        ])
        .with_loss_carryforward(m("80000"))
        .with_valuation_allowance(m("5000"));

    let result = provision(&request);
    assert_eq!(result.current_tax_expense, m("82500"));
    assert_eq!(result.deferred_tax_assets, m("12500"));
    assert_eq!(result.deferred_tax_liabilities, m("15000"));
    assert_eq!(result.deferred_tax_expense, m("2500"), "dtl - dta");
    assert_eq!(result.net_deferred_tax, m("-7500"), "dta - dtl - allowance");
    assert_eq!(result.total_tax_expense, m("85000"));
    assert_eq!(result.effective_rate, m("0.17"));
    assert_eq!(result.loss_carryforward_utilized, m("80000"));
}

#[test]
fn a_loss_making_year_uses_no_loss_allowance_and_no_current_tax() {
    let request =
        ProvisionRequest::new("co", 2026, m("-100000")).with_loss_carryforward(m("500000"));
    let result = provision(&request);
    assert_eq!(result.current_tax_expense, m("0"));
    assert_eq!(
        result.loss_carryforward_utilized,
        m("0"),
        "nothing to absorb it"
    );
    assert_eq!(result.effective_rate, m("0"));
}

#[test]
fn tax_risk_matches_the_service() {
    let risks = vec![
        TaxRiskItem::new("r1", "tp", "transfer_pricing", m("600000"), m("0.4"))
            .mitigated_by(&["docs"]),
        TaxRiskItem::new("r2", "vat", "vat_gap", m("30000"), m("0.2")),
    ];
    let assessment = assess("co", "2026-11-03T00:00:00Z", &risks);
    assert_eq!(assessment.total_exposure, m("630000"));
    assert_eq!(assessment.weighted_exposure, m("246000"));
    assert_eq!(assessment.overall_risk_level, RiskLevel::High);
    assert_eq!(assessment.risk_count, 2);
    assert_eq!(assessment.risks[0]["weighted_score"], "240000.00");
    assert_eq!(assessment.risks[0]["level"], "high");
    assert_eq!(assessment.risks[1]["level"], "low");
    assert_eq!(assessment.recommendations.len(), 5);
    assert_eq!(overall_level(&m("600000")), RiskLevel::Critical);
    assert_eq!(overall_level(&m("100001")), RiskLevel::High);
    assert_eq!(overall_level(&m("25001")), RiskLevel::Medium);
    assert_eq!(overall_level(&m("0")), RiskLevel::Low);
}

#[test]
fn asset_grant_matches_the_service() {
    let request = GrantRequest::new("co", "Solar", m("120000"), GrantType::Asset)
        .from_authority("MoF")
        .over_life(4)
        .against_asset(m("500000"))
        .on_conditions(&["retain jobs"]);
    let result = recognize(&request);
    assert_eq!(result.annual_recognition, m("30000"));
    assert_eq!(result.annual_amortization, m("30000"));
    assert_eq!(result.deferred_income_balance, m("90000"));
    assert_eq!(result.grant_type, "asset");
    assert_eq!(result.recognition_method, "deferred_income");
    assert_eq!(
        result.journal_entries,
        vec!["Dr Bank 120000.00", "Cr Deferred Income 120000.00"]
    );
    assert_eq!(
        result.disclosure_notes,
        vec![
            "Grant received from MoF",
            "Recognized over 4 years",
            "Conditions: retain jobs"
        ]
    );
}

#[test]
fn income_grant_matches_the_service_including_its_wording() {
    let request = GrantRequest::new("co", "Wage", m("50000"), GrantType::Income);
    let result = recognize(&request);
    assert_eq!(result.annual_recognition, m("50000"));
    assert_eq!(result.deferred_income_balance, m("0"));
    assert_eq!(
        result.disclosure_notes,
        vec![
            "Grant received from government authority",
            "Recognized over 5 years",
            "Conditions: None specified"
        ]
    );
}

#[test]
fn xbrl_validation_matches_the_service() {
    let request = XbrlRequest::new("co", 2026, "E", "LEI1").with_concepts(vec![
        FinancialConcept::new("RevenueFromContracts", m("1234567.891")),
        FinancialConcept::new("Assets", m("900000")),
    ]);
    let result = generate(&request, "2026-11-03T00:00:00Z");
    assert_eq!(result.validation_status, "invalid");
    assert_eq!(
        result.validation_errors,
        vec![
            "Missing required concept: ProfitLoss",
            "Missing required concept: Liabilities",
            "Missing required concept: Equity"
        ]
    );
    assert_eq!(result.concept_count, 2);
    assert_eq!(result.xbrl_facts[0]["value"], "1234567.89");
    assert_eq!(
        result.xbrl_facts[0]["taxonomy_ref"],
        "ifrs-full:RevenueFromContracts"
    );
    assert_eq!(result.filing_metadata["reporting_period"], "FY2026");
}

#[test]
fn a_complete_xbrl_filing_validates() {
    let request = XbrlRequest::new("co", 2026, "E", "LEI1").with_concepts(
        crate::xbrl::REQUIRED_CONCEPTS
            .iter()
            .map(|concept| FinancialConcept::new(concept, m("100")))
            .collect(),
    );
    let result = generate(&request, "2026-11-03T00:00:00Z");
    assert_eq!(result.validation_status, "valid");
    assert!(result.validation_errors.is_empty());
}

#[test]
fn a_long_amount_keeps_its_cent() {
    let sale = VatTransaction::new("sale", m("123456789012345678901.20"), "standard");
    let result = prepare(&VatReturnRequest::new("co", "2026-Q1").with_outputs(vec![sale]));
    let answer = serde_json::to_value(result).expect("an answer");
    assert_eq!(answer["standard_rated_sales"], "123456789012345678901.20");
    assert_eq!(answer["net_vat_payable"], "18518518351851851835.18");
}
