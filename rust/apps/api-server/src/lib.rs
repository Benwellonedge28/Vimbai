#![forbid(unsafe_code)]
//! HTTP surface for the Vimbai calculation library.
//!
//! Every calculator in this crate is a pure function of its JSON payload, and every
//! one of them runs the same code the Python seam binds to. The point of the service
//! is to let the Python services retire: once a calculator answers here, the FastAPI
//! service in front of it holds nothing but routing.
//!
//! Money is carried as a decimal string wherever a figure is an amount, so no amount
//! is rounded on its way through the wire.

use axum::{
    extract::{Path, RawQuery, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

pub mod accounting_book;
pub mod accounting_standards;
mod device_quarantine;
mod journal_delegation;
mod journal_read;
mod journal_trust;
mod journal_workflow;
mod offline_staging;
mod protected_sharing;

pub mod code_delivery;
mod graphql_door;
pub mod idempotency;
pub mod identity;
pub mod limits;
pub mod outbound;
pub mod pagination;
pub mod records;
pub mod service_bank_feed;
pub mod service_inventory;
pub mod sockets;
pub mod tenancy_gate;

pub type Calculator = fn(&Value) -> Result<Value, String>;

/// The registered calculators, by the name clients call them.
pub fn calculators() -> BTreeMap<&'static str, Calculator> {
    let mut map: BTreeMap<&'static str, Calculator> = BTreeMap::new();
    map.insert(
        "internal-control-evaluation",
        advisory::audit::controls_from_json as Calculator,
    );
    map.insert("target-costing", cost_accounting::target_cost::evaluate);
    map.insert("divestiture", group_accounting::divestiture::evaluate);
    map.insert(
        "deal-structuring-structure",
        capital_valuation::corporate_events::deal_from_json,
    );
    map.insert(
        "post-merger-track",
        capital_valuation::corporate_events::joining_from_json,
    );
    map.insert(
        "synergy-analysis-analyze",
        capital_valuation::corporate_events::gains_from_json,
    );
    map.insert(
        "merger-valuation-value",
        capital_valuation::merger::value_from_json,
    );
    map.insert(
        "scenario-budget-analyze",
        budgeting_services::scenario_budget::scenario_budget_from_json,
    );
    map.insert(
        "profit-loss-prepare",
        budgeting_services::profit_loss::profit_loss_prepare_from_json,
    );
    map.insert(
        "profit-loss-compare",
        budgeting_services::profit_loss::profit_loss_compare_from_json,
    );
    map.insert(
        "suspense-error-analyze",
        accounting::suspense::suspense_error_from_json,
    );
    map.insert(
        "bank-fees-analyze",
        reporting::analysis::bank_fees_from_json,
    );
    map.insert(
        "interest-coverage-analyze",
        reporting::analysis::coverage_from_json,
    );
    map.insert("annual-report-prepare", reporting::annual::report_from_json);
    map.insert("financial-report-generate", |payload| {
        reporting::financial::report_from_json(&dated(payload, "report_date"))
    });
    map.insert("management-report-generate", |payload| {
        reporting::management::report_from_json(&dated(payload, "report_date"))
    });
    map.insert("regulatory-report-generate", |payload| {
        reporting::regulatory::report_from_json(&dated(payload, "prepared_on"))
    });
    map.insert("kpi-tracking-track", reporting::analysis::goals_from_json);
    map.insert("eps", ratios_statements::investor_metrics::eps_from_json);
    map.insert(
        "payroll-accounting-process",
        equity_payroll::payroll_accounting::process_from_json,
    );
    map.insert("payroll-run", equity_payroll::payroll::run_from_json);
    map.insert("payroll-taxes", equity_payroll::payroll::taxes_from_json);
    map.insert(
        "business-valuation",
        (|payload| {
            capital_valuation::valuation::value_business_from_json(&dated(
                payload,
                "valuation_date",
            ))
        }) as Calculator,
    );
    map.insert(
        "business-valuation-wacc",
        capital_valuation::valuation::wacc_from_json,
    );
    map.insert(
        "business-valuation-capm",
        capital_valuation::valuation::capm_from_json,
    );
    map.insert(
        "business-valuation-precedent-transaction",
        capital_valuation::valuation::precedent_transaction_from_json,
    );
    map.insert(
        "business-valuation-book-value",
        capital_valuation::valuation::book_value_from_json,
    );
    map.insert(
        "financial-statements-prepare",
        ratios_statements::statements::prepare_from_json,
    );
    map.insert("ifrs-15-recognize", ifrs::revenue::recognize_from_json);
    map.insert(
        "ifrs-15-variable-consideration",
        ifrs::revenue::variable_from_json,
    );
    map.insert(
        "ifrs-15-standalone-selling-price",
        ifrs::revenue::standalone_price_from_json,
    );
    map.insert(
        "ifrs-15-progress-measurement",
        ifrs::revenue::progress_from_json,
    );
    map.insert("ifrs-15-customer-options", ifrs::revenue::option_from_json);
    map.insert(
        "ifrs-15-modification",
        ifrs::revenue::modification_from_json,
    );
    map.insert("ifrs-2-calculate", ifrs::share_based::grants_from_json);
    map.insert(
        "ifrs-2-fair-value-equity-instruments",
        ifrs::share_based::fair_value_from_json,
    );
    map.insert(
        "ifrs-2-performance-condition",
        ifrs::share_based::condition_from_json,
    );
    map.insert(
        "ifrs-2-modification",
        ifrs::share_based::modification_from_json,
    );
    map.insert(
        "ifrs-2-group-transaction",
        ifrs::share_based::group_from_json,
    );
    map.insert("ifrs-9-classify", ifrs::instruments::classify_from_json);
    map.insert(
        "ifrs-9-sppi-test",
        ifrs::instruments::principal_and_interest_from_json,
    );
    map.insert(
        "ifrs-9-business-model",
        ifrs::instruments::business_model_from_json,
    );
    map.insert(
        "ifrs-9-ecl-general",
        ifrs::instruments::expected_loss_from_json,
    );
    map.insert(
        "ifrs-9-ecl-simplified",
        ifrs::instruments::customers_loss_from_json,
    );
    map.insert(
        "ifrs-9-hedge-effectiveness",
        ifrs::instruments::hedge_from_json,
    );
    map.insert(
        "ifrs-16-calculate",
        ifrs::lease_accounting::measure_from_json,
    );
    map.insert(
        "ifrs-16-lease-liability",
        ifrs::lease_accounting::schedule_from_json,
    );
    map.insert(
        "ifrs-16-renewal-options",
        ifrs::lease_accounting::extension_from_json,
    );
    map.insert(
        "ifrs-16-variable-lease-payments",
        ifrs::lease_accounting::variable_from_json,
    );
    map.insert(
        "ifrs-16-sale-leaseback",
        ifrs::lease_accounting::sale_and_leaseback_from_json,
    );
    map.insert("interim-reporting-prepare", ifrs::interim::report_from_json);
    map.insert(
        "lease-management-calculate",
        ifrs::lease_management::measure_from_json,
    );
    map.insert(
        "lease-management-payment",
        ifrs::lease_management::payment_from_json,
    );
    map.insert(
        "statutory-filing-assess",
        tax::statutory_filing_assess_from_json,
    );
    map.insert(
        "tax-return-preparation-prepare",
        tax::tax_return_preparation_from_json,
    );
    map.insert(
        "business-documents-generate",
        reporting::documents::document_from_json,
    );
    map.insert(
        "business-documents-generate-batch",
        reporting::documents::documents_from_json,
    );
    map.insert(
        "management-accounts-prepare",
        ratios_statements::management_accounts::prepare_from_json,
    );
    map.insert("management-dashboard-generate", |payload| {
        ratios_statements::management_pack::dashboard_from_json(&dated(payload, "dashboard_date"))
    });
    for (name, calculator) in [
        (
            "income-statement-prepare",
            ratios_statements::income_statement::prepare_from_json as Calculator,
        ),
        (
            "working-capital-analyze",
            ratios_statements::working_capital::analyze_from_json,
        ),
        (
            "working-capital-finance",
            ratios_statements::working_capital::finance_from_json,
        ),
        (
            "working-capital-factoring",
            ratios_statements::working_capital::factoring_from_json,
        ),
        (
            "working-capital-optimize",
            ratios_statements::working_capital::optimize_from_json,
        ),
        (
            "comparative-statements-analyze",
            ratios_statements::comparative::analyze_from_json,
        ),
        (
            "comparative-statements-horizontal",
            ratios_statements::comparative::horizontal_from_json,
        ),
        (
            "comparative-statements-trend",
            ratios_statements::comparative::trend_from_json,
        ),
        (
            "comparative-statements-variance",
            ratios_statements::comparative::variance_from_json,
        ),
        (
            "comparative-statements-example",
            ratios_statements::comparative::example_from_json,
        ),
    ] {
        map.insert(name, calculator);
    }
    map.insert(
        "financial-planning-plan",
        ratios_statements::management_pack::plan_from_json,
    );
    map.insert(
        "operational-risk-assess",
        market_risk::operational_risk_from_json,
    );
    map.insert(
        "croic",
        ratios_statements::investor_metrics::croic_from_json,
    );
    map.insert("amortization", assets::amortization_from_json);
    map.insert("depreciation", assets::depreciation_batch_from_json);
    map.insert("depreciation-method", assets::depreciation_method_from_json);
    map.insert("fixed-assets", assets::analyze_fixed_assets_from_json);
    map.insert("goodwill", assets::impairment_test_from_json);
    map.insert(
        "investment-property-fair-value-model",
        assets::fair_value_model_from_json,
    );
    map.insert(
        "investment-property-cost-model",
        assets::cost_model_from_json,
    );
    map.insert("investment-property-transfer", assets::transfer_from_json);
    map.insert(
        "investment-property-fair-value-disclosure",
        assets::disclosure_from_json,
    );
    map.insert("investment-property-yields", assets::yields_from_json);
    map.insert("biological-assets-measure", assets::measure_from_json);
    map.insert(
        "biological-assets-fair-value-level1",
        assets::level1_from_json,
    );
    map.insert(
        "biological-assets-fair-value-level2",
        assets::level2_from_json,
    );
    map.insert(
        "biological-assets-fair-value-level3",
        assets::level3_from_json,
    );
    map.insert(
        "biological-assets-consumable-bearer-distinction",
        assets::biological_classify_from_json,
    );
    map.insert(
        "biological-assets-disclosure-template",
        assets::biological_disclosure_from_json,
    );
    map.insert(
        "disposal-account-calculate",
        assets::disposal_calculate_from_json,
    );
    map.insert("disposal-account-post", assets::disposal_post_from_json);
    map.insert(
        "inventory-valuation",
        performance_measures::inventory_from_json,
    );
    map.insert("eva", ratios_statements::investor_metrics::eva_from_json);
    // the endpoint's own payload: parent figures, nested subsidiary accounts, and
    // the presentation the service published around the consolidated core
    map.insert(
        "consolidation",
        group_accounting::consolidation::consolidate_statement_from_json,
    );
    map.insert("options-pricing", market_risk::options::pricing_from_json);
    // the cost-accounting endpoints, each named after the service and the path the
    // service published it on
    map.insert(
        "activity-based-costing-calculate",
        cost_accounting::activity_based::calculate_from_json,
    );
    map.insert(
        "throughput-accounting-analyze",
        cost_accounting::throughput::analyse_from_json,
    );
    map.insert(
        "standard-cost-material-standard",
        cost_accounting::standard_cost::material_from_json,
    );
    map.insert(
        "standard-cost-labour-standard",
        cost_accounting::standard_cost::labour_from_json,
    );
    map.insert(
        "standard-cost-overhead-standard",
        cost_accounting::standard_cost::overhead_from_json,
    );
    map.insert(
        "standard-cost-total-standard",
        cost_accounting::standard_cost::total_from_json,
    );
    map.insert(
        "standard-cost-per-unit",
        cost_accounting::standard_cost::per_unit_from_json,
    );
    map.insert(
        "standard-cost-variance-analysis",
        cost_accounting::standard_cost::variance_from_json,
    );
    map.insert(
        "actual-cost-material-actual",
        cost_accounting::actual_cost::material_from_json,
    );
    map.insert(
        "actual-cost-labour-actual",
        cost_accounting::actual_cost::labour_from_json,
    );
    map.insert(
        "actual-cost-total-actual",
        cost_accounting::actual_cost::total_from_json,
    );
    map.insert(
        "actual-cost-compare-to-budget",
        cost_accounting::actual_cost::against_budget_from_json,
    );
    map.insert(
        "actual-cost-variance-breakdown",
        cost_accounting::actual_cost::breakdown_from_json,
    );
    map.insert(
        "budgeted-cost-create",
        cost_accounting::budgeted_cost::create_from_json,
    );
    map.insert(
        "budgeted-cost-flexible-budget",
        cost_accounting::budgeted_cost::flexible_from_json,
    );
    map.insert(
        "budgeted-cost-total-budget",
        cost_accounting::budgeted_cost::total_from_json,
    );
    map.insert(
        "budgeted-cost-compare-output",
        cost_accounting::budgeted_cost::compare_output_from_json,
    );
    map.insert(
        "budgeted-cost-cost-breakdown",
        cost_accounting::budgeted_cost::breakdown_from_json,
    );
    map.insert(
        "prime-cost-calculate",
        cost_accounting::prime_cost::prime_cost_from_json,
    );
    map.insert(
        "prime-cost-calculate-with-items",
        cost_accounting::prime_cost::from_items_from_json,
    );
    map.insert(
        "cost-centre-summary-generate",
        cost_accounting::cost_centre::summary_from_json,
    );
    map.insert(
        "overhead-apportionment-apportion",
        cost_accounting::overhead_apportionment::apportion_from_json,
    );
    map.insert(
        "limiting-factor-analyze",
        cost_accounting::limiting_factor::analyse_from_json,
    );
    map.insert(
        "limiting-factor-compare-products",
        cost_accounting::limiting_factor::compare_from_json,
    );
    map.insert(
        "order-acceptance-analyze",
        cost_accounting::order_acceptance::analyse_from_json,
    );
    map.insert(
        "consolidation-eliminations",
        group_accounting::consolidation_views::eliminations_from_json,
    );
    map.insert(
        "consolidation-nci-calculation",
        group_accounting::consolidation_views::nci_from_json,
    );
    map.insert(
        "consolidation-goodwill-calculation",
        group_accounting::consolidation_views::goodwill_calculation_from_json,
    );
    map.insert(
        "consolidation-currency-translation",
        group_accounting::consolidation_views::currency_translation_from_json,
    );
    map.insert(
        "consolidation-validate",
        group_accounting::consolidation_views::validate_from_json,
    );
    map.insert(
        "corporate-tax-calculate",
        tax::statutory::statutory_from_json,
    );
    map.insert(
        "corporate-tax-compute",
        tax::statutory::compute_tax_from_json,
    );
    map.insert(
        "regulatory-ratio-calculate",
        bridge::http::regulatory_ratio_from_json,
    );
    map.insert("tax-risk-assess", bridge::http::tax_risk_from_json);
    map.insert("group-tax-consolidate", bridge::http::group_tax_from_json);
    map.insert(
        "vat-reporting-prepare-return",
        bridge::http::vat_return_from_json,
    );
    map.insert("government-grants-recognize", bridge::http::grant_from_json);
    map.insert(
        "balanced-scorecard-score",
        bridge::http::scorecard_from_json,
    );
    map.insert(
        "financial-distress-prediction-predict",
        bridge::http::distress_from_json,
    );
    map.insert(
        "fraud-risk-assessment-assess",
        bridge::http::fraud_risk_from_json,
    );
    map.insert(
        "pension-accounting-calculate",
        bridge::http::pension_from_json,
    );
    map.insert(
        "partnership-accounting-allocate",
        bridge::http::partnership_allocation_from_json,
    );
    map.insert(
        "partnership-sale-goodwill",
        bridge::http::partnership_goodwill_from_json,
    );
    map.insert(
        "partnership-sale-retirement",
        bridge::http::partner_buyout_from_json,
    );
    map.insert(
        "cost-accounting-job-cost",
        cost_accounting::cost_accounting_core::job_cost_from_json,
    );
    map.insert(
        "cost-accounting-standards",
        cost_accounting::cost_accounting_core::standards_from_json,
    );
    map.insert(
        "cost-of-capital-calculate",
        cost_accounting::cost_of_capital::cost_of_capital_from_json,
    );
    map.insert(
        "cost-of-capital-from-percent",
        cost_accounting::cost_of_capital::cost_of_capital_percent_from_json,
    );
    map.insert(
        "cost-of-capital-wacc",
        cost_accounting::cost_of_capital::wacc_from_json,
    );
    map.insert(
        "cost-of-capital-simple-rate",
        cost_accounting::cost_of_capital::simple_rate_from_json,
    );
    map.insert(
        "cost-of-capital-compound-rate",
        cost_accounting::cost_of_capital::compound_rate_from_json,
    );
    map.insert(
        "interest-between-dates",
        capital_valuation::interest_dates::interest_between_dates_from_json,
    );
    map.insert(
        "cost-of-capital-list",
        cost_accounting::cost_of_capital::list_from_json,
    );
    map.insert(
        "order-acceptance-one-time-order",
        cost_accounting::order_acceptance::one_time_from_json,
    );

    map.insert(
        "du-pont",
        ratios_statements::investor_metrics::du_pont_from_json,
    );
    map.insert(
        "asset-turnover",
        ratios_statements::investor_metrics::asset_turnover_from_json,
    );
    map.insert(
        "capital-expenditure-budget",
        budgeting::capex::prepare_from_json,
    );
    map.insert(
        "substantive-testing",
        advisory::substantive_testing::evaluate,
    );
    map.insert(
        "household-finance-analyze",
        advisory::studies::household_from_json,
    );
    map.insert(
        "fund-management-analyze",
        advisory::portfolios::fund_from_json,
    );
    map.insert(
        "investment-portfolio-analyze",
        advisory::portfolios::portfolio_from_json,
    );
    map.insert(
        "interest-rate-risk-analyze",
        advisory::portfolios::rates_from_json,
    );
    map.insert(
        "cash-pooling-analyze",
        advisory::treasury::pooling_from_json,
    );
    map.insert(
        "director-emoluments-analyze",
        advisory::treasury::emoluments_from_json,
    );
    map.insert(
        "construction-contracts-analyze",
        advisory::contracts::from_json,
    );
    map.insert(
        "analytical-procedures-analyze",
        advisory::audit::procedures_from_json,
    );
    map.insert(
        "profitability-index-analyze",
        advisory::studies::projects_from_json,
    );
    map.insert(
        "share-options-analyze",
        advisory::studies::share_options_from_json,
    );
    map.insert(
        "related-party-analyze",
        advisory::studies::related_parties_from_json,
    );
    map.insert(
        "events-after-reporting-analyze",
        advisory::studies::later_events_from_json,
    );
    map.insert("debt-covenants-analyze", |payload| {
        advisory::treasury::covenants_from_json(&dated(payload, "analysis_date"))
    });
    map.insert("transfer-pricing-analyze", |payload| {
        advisory::audit::transfer_pricing_from_json(&dated(payload, "analysis_date"))
    });
    map.insert(
        "payment-optimization",
        treasury_fx::payment_optimization::evaluate,
    );
    map.insert(
        "net-realizable-value",
        performance_measures::realizable::net_realizable_value_from_json,
    );
    map.insert(
        "nrv-scrap-value",
        performance_measures::realizable::scrap_value_from_json,
    );
    map.insert(
        "nrv-residual-value",
        performance_measures::realizable::residual_value_from_json,
    );
    map.insert(
        "nrv-inventory",
        performance_measures::realizable::inventory_nrv_from_json,
    );
    map.insert(
        "nrv-compare-cost",
        performance_measures::realizable::compare_cost_nrv_from_json,
    );
    map.insert(
        "acquisition",
        (|p| via_seam(bridge::assurance::acquisition_json, p)) as Calculator,
    );
    map.insert(
        "capex-budget",
        (|p| via_seam(bridge::assurance::capex_budget_json, p)) as Calculator,
    );
    map.insert(
        "control-evaluation",
        (|p| via_seam(bridge::assurance::control_evaluation_json, p)) as Calculator,
    );
    map.insert(
        "controls",
        (|p| via_seam(bridge::assurance::controls_json, p)) as Calculator,
    );
    map.insert(
        "credit",
        (|p| via_seam(bridge::assurance::credit_json, p)) as Calculator,
    );
    map.insert(
        "credit-risk",
        (|p| via_seam(bridge::assurance::credit_risk_json, p)) as Calculator,
    );
    map.insert(
        "distress",
        (|p| via_seam(bridge::assurance::distress_json, p)) as Calculator,
    );
    map.insert(
        "fraud-risk",
        (|p| via_seam(bridge::assurance::fraud_risk_json, p)) as Calculator,
    );
    map.insert(
        "fx-convert",
        (|p| via_seam_today(bridge::assurance::fx_convert_json, p)) as Calculator,
    );
    map.insert(
        "fx-hedge",
        (|p| via_seam(bridge::assurance::fx_hedge_json, p)) as Calculator,
    );
    map.insert(
        "goodwill-impairment",
        (|p| via_seam(bridge::assurance::goodwill_impairment_json, p)) as Calculator,
    );
    map.insert(
        "grant",
        (|p| via_seam(bridge::assurance::grant_json, p)) as Calculator,
    );
    map.insert(
        "group-tax",
        (|p| via_seam(bridge::assurance::group_tax_json, p)) as Calculator,
    );
    map.insert(
        "inventory",
        (|p| via_seam(bridge::assurance::inventory_json, p)) as Calculator,
    );
    map.insert(
        "nrv",
        (|p| via_seam(bridge::assurance::nrv_json, p)) as Calculator,
    );
    map.insert(
        "nrv-compare",
        (|p| via_seam(bridge::assurance::nrv_compare_json, p)) as Calculator,
    );
    map.insert(
        "options-price",
        (|p| via_seam(bridge::assurance::options_price_json, p)) as Calculator,
    );
    map.insert(
        "partner-buyout",
        (|p| via_seam(bridge::assurance::partner_buyout_json, p)) as Calculator,
    );
    map.insert(
        "partnership-allocation",
        (|p| via_seam(bridge::assurance::partnership_allocation_json, p)) as Calculator,
    );
    map.insert(
        "partnership-goodwill",
        (|p| via_seam(bridge::assurance::partnership_goodwill_json, p)) as Calculator,
    );
    map.insert(
        "pd-historical",
        (|p| via_seam(bridge::assurance::pd_historical_json, p)) as Calculator,
    );
    map.insert(
        "pension",
        (|p| via_seam(bridge::assurance::pension_json, p)) as Calculator,
    );
    map.insert(
        "profit",
        (|p| via_seam(bridge::assurance::profit_json, p)) as Calculator,
    );
    map.insert("profit-calculate", (|p| profit_calculate(p)) as Calculator);
    map.insert(
        "profit-from-cash-flow",
        (|p| profit_from_cash_flow(p)) as Calculator,
    );
    map.insert(
        "profit-average-profit",
        (|p| profit_average_profit(p)) as Calculator,
    );
    map.insert(
        "profit-average-accounting-profit",
        (|p| profit_average_accounting_profit(p)) as Calculator,
    );
    map.insert(
        "profit-net-profit",
        (|p| profit_net_profit(p)) as Calculator,
    );
    map.insert(
        "profit-profit-compare",
        (|p| profit_compare(p)) as Calculator,
    );
    map.insert(
        "regulatory-ratio",
        (|p| via_seam(bridge::assurance::regulatory_ratio_json, p)) as Calculator,
    );
    map.insert(
        "residual",
        (|p| via_seam(bridge::assurance::residual_json, p)) as Calculator,
    );
    map.insert(
        "scorecard",
        (|p| via_seam(bridge::assurance::scorecard_json, p)) as Calculator,
    );
    map.insert(
        "scrap",
        (|p| via_seam(bridge::assurance::scrap_json, p)) as Calculator,
    );
    map.insert(
        "tax-risk",
        (|p| via_seam(bridge::assurance::tax_risk_json, p)) as Calculator,
    );
    map.insert(
        "var",
        (|p| via_seam(bridge::assurance::var_json, p)) as Calculator,
    );
    map.insert(
        "vat-return",
        (|p| via_seam(bridge::assurance::vat_return_json, p)) as Calculator,
    );
    map.insert(
        "xbrl",
        (|p| via_seam_today(bridge::assurance::xbrl_json, p)) as Calculator,
    );
    map.insert(
        "margin-of-safety",
        cost_accounting::margin_safety::margin_from_json,
    );
    map.insert(
        "arr-decision",
        capital_valuation::capital_returns::return_decision_from_json,
    );
    map.insert(
        "discounted-payback",
        capital_valuation::capital_returns::discounted_payback_from_json,
    );
    map.insert("treasury-analytics", treasury_fx::analytics::from_json);
    map.insert(
        "accounting-rate-return-calculate",
        capital_valuation::capital_returns::accounting_return_from_json,
    );
    map.insert(
        "accounting-rate-return-from-annual-profits",
        capital_valuation::capital_returns::return_from_profits_from_json,
    );
    map.insert(
        "accounting-rate-return-average-profit",
        capital_valuation::capital_returns::average_profit_from_json,
    );
    map.insert(
        "accounting-rate-return-average-capital",
        capital_valuation::capital_returns::average_capital_from_json,
    );
    map.insert(
        "accounting-rate-return-compare",
        capital_valuation::capital_returns::compare_returns_from_json,
    );
    map.insert(
        "accounting-rate-return-decision",
        capital_valuation::capital_returns::return_decision_from_json,
    );
    map.insert(
        "discount-factor-calculate",
        capital_valuation::capital_returns::discount_factor_from_json,
    );
    map.insert(
        "discount-factor-calculate-percent",
        capital_valuation::capital_returns::discount_factor_from_json,
    );
    map.insert(
        "discount-factor-annuity-factor",
        capital_valuation::capital_returns::annuity_factor_from_json,
    );
    map.insert(
        "discount-factor-annuity-factor-percent",
        capital_valuation::capital_returns::annuity_factor_from_json,
    );
    map.insert(
        "discount-factor-table",
        capital_valuation::capital_returns::factor_table_from_json,
    );
    map.insert(
        "discount-factor-table-range",
        capital_valuation::capital_returns::factor_range_from_json,
    );
    map.insert(
        "marginal-costing-contribution",
        cost_accounting::marginal::contribution_from_json,
    );
    map.insert(
        "marginal-costing-profit-forecast",
        cost_accounting::marginal::forecast_from_json,
    );
    map.insert(
        "marginal-costing-cost-item",
        cost_accounting::marginal::cost_item_from_json,
    );
    map.insert(
        "marginal-costing-income-statement",
        cost_accounting::marginal::income_statement_from_json,
    );
    map.insert("segment-reporting-report", ifrs::segments::report_from_json);
    map.insert(
        "interim-reporting-year-to-date",
        ifrs::interim::year_to_date_from_json,
    );
    map.insert(
        "interim-reporting-effective-tax-rate",
        ifrs::interim::effective_tax_rate_from_json,
    );
    map.insert(
        "currency-hedging-analyze",
        treasury_fx::fx_hedging::analyze_from_json,
    );
    map.insert(
        "commodity-hedging-analyze",
        treasury_fx::hedging_analytics::commodities_from_json,
    );
    map.insert(
        "futures-hedging-analyze",
        treasury_fx::hedging_analytics::futures_from_json,
    );
    map.insert(
        "interest-rate-hedging-analyze",
        treasury_fx::hedging_analytics::interest_from_json,
    );
    map.insert(
        "cross-currency-swap-value",
        treasury_fx::derivatives::cross_currency_from_json,
    );
    map.insert("cash-optimization", treasury_fx::cash::optimize_from_json);
    map.insert(
        "bank-reconciliation",
        treasury_fx::cash::reconcile_from_json,
    );
    map.insert("liquidity-ratios", treasury_fx::cash::ratios_from_json);
    map.insert("cash-flow-forecast", treasury_fx::cash_forecast::from_json);
    map.insert(
        "credit-derivatives-analyze",
        treasury_fx::credit_derivatives::from_json,
    );
    map.insert("swap-value", treasury_fx::derivatives::swaps_from_json);
    map.insert("exotic-derivatives-price", treasury_fx::exotics::from_json);
    map.insert(
        "forward-contracts-analyze",
        treasury_fx::forwards::from_json,
    );
    map.insert(
        "liquidity-forecast",
        treasury_fx::liquidity::forecast_from_json,
    );
    map.insert(
        "liquidity-analyze",
        treasury_fx::liquidity::coverage_from_json,
    );
    map.insert(
        "liquidity-risk-analyze",
        treasury_fx::liquidity::risk_from_json,
    );
    map.insert(
        "treasury-operations-analyze",
        treasury_fx::operations::from_json,
    );
    map.insert(
        "multi-currency-convert",
        (|p| multi_currency_convert(p)) as Calculator,
    );
    map.insert(
        "multi-currency-hedge",
        (|p| multi_currency_hedge(p)) as Calculator,
    );
    map.insert(
        "multi-currency-transaction",
        (|p| multi_currency_transaction(p)) as Calculator,
    );
    map.insert(
        "foreign-currency-translation-translate",
        treasury_fx::fx_translation::from_json,
    );
    map.insert(
        "provisions-contingencies-assess",
        ifrs::provisions::assess_from_json,
    );
    map.insert(
        "acquisition-financing-structure",
        capital_valuation::acquisition_financing::structure_from_json,
    );
    map.insert(
        "project-accounting-costs",
        reporting::project_accounting::costs_from_json,
    );
    map.insert(
        "project-accounting-budget",
        reporting::project_accounting::budget_from_json,
    );
    map.insert(
        "project-accounting-wip",
        reporting::project_accounting::progress_from_json,
    );
    map.insert(
        "business-combination-acquire",
        group_accounting::business_combination_from_json,
    );
    map.insert(
        "audit-evidence-evaluate",
        assurance::audit_evidence_from_json,
    );
    map.insert("going-concern-assess", going_concern);
    map.insert(
        "corporate-governance-assess",
        assurance::corporate_governance_from_json,
    );
    map.insert("due-diligence-assess", assurance::due_diligence_from_json);
    map.insert("esg-reporting-report", reporting::esg::report_from_json);
    map.insert("xbrl-reporting-generate", reporting::xbrl::filing_from_json);
    map.insert(
        "ratio-analysis-ratios",
        ratios_statements::ratio_analysis::ratios_from_json,
    );
    map.insert(
        "ratio-analysis-peer-comparison",
        ratios_statements::ratio_analysis::peer_comparison_from_json,
    );
    map.insert(
        "ratio-analysis-trend",
        ratios_statements::ratio_analysis::trend_from_json,
    );
    map.insert("tax-calculate", tax::tax_calculate_from_json);
    map.insert("tax-provision", tax::tax_provision_from_json);
    map.insert("tax-transfer-pricing", tax::tax_transfer_pricing_from_json);
    map.insert("tax-compliance", tax::tax_compliance_from_json);
    map.insert(
        "trial-balance-generate",
        ratios_statements::trial_balance::generate_from_json,
    );
    map.insert(
        "trial-balance-from-ledgers",
        ratios_statements::trial_balance::generate_from_json,
    );
    map.insert(
        "trial-balance-validate",
        ratios_statements::trial_balance::validate_from_json,
    );
    map.insert(
        "trial-balance-classification-summary",
        ratios_statements::trial_balance::classification_summary_from_json,
    );
    map.insert(
        "trial-balance-adjusted",
        ratios_statements::trial_balance::adjusted_from_json,
    );
    map.insert(
        "mva-service-calculate",
        capital_valuation::growth::market_value_added_from_json,
    );
    map.insert(
        "sustainable-growth-calculate",
        capital_valuation::growth::sustainable_growth_from_json,
    );
    map.insert(
        "asset-allocation-allocate",
        capital_valuation::allocation::mix_from_json,
    );
    map.insert(
        "project-appraisal-appraise",
        capital_valuation::appraisal::project_from_json,
    );
    map.insert(
        "portfolio-optimization-optimize",
        capital_valuation::allocation::portfolio_from_json,
    );
    map.insert(
        "capital-allocation-allocate",
        capital_valuation::capital_budgeting::allocation_from_json,
    );
    map.insert(
        "investment-appraisal-appraise",
        capital_valuation::appraisal::investments_from_json,
    );
    map.insert(
        "capital-budgeting-analyze",
        capital_valuation::capital_budgeting::budget_from_json,
    );
    map.insert(
        "risk-return-analyze",
        capital_valuation::risk_return::analyse_from_json,
    );
    map.insert(
        "time-value-future-value",
        capital_valuation::time_value::future_value_from_json,
    );
    map.insert(
        "time-value-present-value",
        capital_valuation::time_value::present_value_from_json,
    );
    map.insert(
        "time-value-simple-interest",
        capital_valuation::time_value::simple_interest_from_json,
    );
    map.insert(
        "time-value-effective-rate",
        capital_valuation::time_value::effective_rate_from_json,
    );
    map.insert(
        "time-value-annuity",
        capital_valuation::time_value::annuity_from_json,
    );
    map.insert(
        "time-value-loan-repayment",
        capital_valuation::time_value::loan_repayment_from_json,
    );
    map.insert(
        "time-value-cash-flows",
        capital_valuation::time_value::cash_flows_from_json,
    );
    map.insert(
        "time-value-perpetuity",
        capital_valuation::time_value::perpetuity_from_json,
    );
    map.insert(
        "margin-of-safety-from-data",
        cost_accounting::margin_safety::margin_from_data_from_json,
    );
    map.insert(
        "margin-of-safety-target-sales",
        cost_accounting::margin_safety::sales_for_target_from_json,
    );
    map.insert(
        "equivalent-units-calculate",
        cost_accounting::equivalent_units::equivalent_units_from_json,
    );
    map.insert(
        "make-or-buy-analyze",
        cost_accounting::make_or_buy::analyse_from_json,
    );
    map.insert(
        "lifecycle-cost-calculate",
        cost_accounting::lifecycle::calculate_from_json,
    );
    map.insert(
        "lifecycle-cost-compare",
        cost_accounting::lifecycle::compare_from_json,
    );
    map.insert(
        "material-variance-analyze",
        cost_accounting::material_variance::analyse_from_json,
    );
    map.insert(
        "material-variance-several",
        cost_accounting::material_variance::several_from_json,
    );
    map.insert(
        "overhead-apportionment-batch",
        cost_accounting::overhead_apportionment::several_from_json,
    );
    map.insert(
        "overhead-variance-analyze",
        cost_accounting::overhead_variance::analyse_from_json,
    );
    map.insert(
        "overhead-variance-over-or-under",
        cost_accounting::overhead_variance::over_or_under_from_json,
    );
    map.insert(
        "overhead-variance-capacity",
        cost_accounting::overhead_variance::capacity_from_json,
    );
    map.insert(
        "overhead-variance-treatment",
        cost_accounting::overhead_variance::treatment_from_json,
    );
    map.insert(
        "total-production-cost-calculate",
        cost_accounting::total_production_cost::calculate_from_json,
    );
    map.insert(
        "labour-variance-analyze",
        variance::labour::labour_from_json,
    );
    map.insert(
        "labour-variance-departments",
        variance::labour::departments_from_json,
    );
    map.insert("sales-variance-analyze", variance::sales::sales_from_json);
    map.insert(
        "sales-variance-contribution",
        variance::sales::contribution_from_json,
    );
    map.insert("cash-budget-prepare", budgeting::cash::prepare_from_json);
    map.insert(
        "zero-based-budget-prepare",
        budgeting::zero_based::prepare_from_json,
    );
    map.insert(
        "master-budget-prepare",
        budgeting::master::prepare_from_json,
    );
    map.insert(
        "flexible-budget-calculate",
        budgeting::flexible::calculate_from_json,
    );
    map.insert(
        "flexible-budget-multi-level",
        budgeting::flexible::multi_level_from_json,
    );
    map.insert(
        "flexible-budget-variance-analysis",
        budgeting::flexible::variance_from_json,
    );
    map
}

#[derive(Clone)]
pub struct AppState {
    pub calculators: Arc<BTreeMap<&'static str, Calculator>>,
}

/// A calculator served at the address the Python service published for it.
///
/// The calculator registry is the one place these sums live, so an address does not get its
/// own copy of the arithmetic: it looks the calculator up by the same name `/calc/{name}`
/// uses. Arguments come from the body and, as with the cost-accounting endpoints, from the
/// query string, because these services took theirs as query parameters.
fn published(name: &'static str) -> axum::routing::MethodRouter<AppState> {
    axum::routing::post(
        move |State(state): State<AppState>,
              RawQuery(query): RawQuery,
              body: Option<Json<Value>>| async move {
            let payload = merge_request(query.as_deref(), body.map(|Json(value)| value));
            match state.calculators.get(name) {
                Some(calculator) => match calculator(&payload) {
                    Ok(answer) => (StatusCode::OK, Json(answer)).into_response(),
                    Err(message) => (
                        StatusCode::UNPROCESSABLE_ENTITY,
                        Json(json!({ "error": message })),
                    )
                        .into_response(),
                },
                None => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": format!("{name} is not registered") })),
                )
                    .into_response(),
            }
        },
    )
}

/// Build the router and, when a broker was configured, start taking events off it.
///
/// The relay is started here rather than in `main` so that anything serving this router - the binary, a test harness, the
/// on-device runtime - gets the same behaviour. With no broker asked for, nothing is started and the statistics say so.
/// The router a deployment serves: the engine behind the door that counts requests and gives each a deadline.
pub fn governed_router() -> Router {
    governed(router())
}

/// Stand in front of any composed router with the door: bounded work in flight, a deadline on each, both from settings.
///
/// Every server this repository ships serves through here rather than calling `limits::govern` with its own idea of the
/// numbers, so a laptop, a cluster node and a sync server are all bounded by the same door read from the same variables.
pub fn governed(router: Router) -> Router {
    limits::govern_deployed(router, limits::Limits::from_env())
}

pub fn router() -> Router {
    let graph = records::from_env();
    start_broker(graph.clone());
    routed(graph)
}

/// Build the on-device router and optionally mount its replica staging endpoint.
pub fn local_router(loopback: bool) -> Result<Router, store::StoreError> {
    let staging = offline_staging::StagingHost::from_environment(loopback)?;
    let graph = records::from_env();
    let extra = match (graph.as_ref(), staging) {
        (Some(graph), Some(host)) => Some(offline_staging::router(graph.clone(), host)),
        _ => None,
    };
    start_broker(graph.clone());
    let router = routed(graph);
    Ok(match extra {
        Some(routes) => router.merge(routes),
        None => router,
    })
}

/// Mount authenticated replica confirmation only on an explicitly configured authority process.
pub fn authoritative_router(loopback: bool) -> Result<Router, store::StoreError> {
    let configuration = offline_staging::StagingHost::confirmation_from_environment(loopback)?;
    let graph = records::from_env();
    let extra = match (graph.as_ref(), configuration) {
        (Some(graph), Some(host)) => {
            Some(offline_staging::confirmation_router(graph.clone(), host))
        }
        _ => None,
    };
    start_broker(graph.clone());
    let router = routed(graph);
    Ok(match extra {
        Some(routes) => router.merge(routes),
        None => router,
    })
}

/// Start this pod's consumer: every event the bus publishes reaches this process's sockets from here.
fn start_broker(graph: Option<records::GraphHandle>) {
    let Some(url) = events::broker::url_from_env() else {
        return;
    };
    let Some(graph) = graph else {
        // with no store there is nothing to record deliveries against, so a broker would be carrying into thin air
        return;
    };
    events::broker::start_consuming(url, move |event| {
        let scope = store::BookScope::new(
            event
                .get("payload")
                .and_then(|payload| payload.get("user_id"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("system"),
            event
                .get("payload")
                .and_then(|payload| payload.get("book_id"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or(""),
        );
        // the same carry the delivery door performs, so a pod reached by the broker answers exactly as one reached over
        // HTTP: one channel, one message shape, one copy per event even when both transports deliver it
        let _ = events::realtime::ingest(
            graph.as_ref(),
            &scope,
            events::sockets::hub(),
            &event,
            events::realtime::DEDUPE_WINDOW,
        );
    });
}

/// The whole engine on a given store: every calculator, and the record routes behind the tenancy gate and the
/// idempotency layer. Public so a test can serve exactly what a deployment serves rather than a replica of it.
pub fn routed(graph: Option<records::GraphHandle>) -> Router {
    let state = AppState {
        calculators: Arc::new(calculators()),
    };
    let calculations = Router::new()
        .route("/health", get(health))
        .route("/calculators", get(list))
        .route("/calc/:name", post(run))
        // biological assets and investment property publish these beside their prefix, so a client
        // calls the service's own address and the engine answers from the same calculator
        .route(
            "/biological-assets/measure",
            published("biological-assets-measure"),
        )
        .route(
            "/biological-assets/fair-value-level1",
            published("biological-assets-fair-value-level1"),
        )
        .route(
            "/biological-assets/fair-value-level2",
            published("biological-assets-fair-value-level2"),
        )
        .route(
            "/biological-assets/fair-value-level3",
            published("biological-assets-fair-value-level3"),
        )
        .route(
            "/biological-assets/consumable-bearer-distinction",
            published("biological-assets-consumable-bearer-distinction"),
        )
        .route(
            "/biological-assets/disclosure-template",
            published("biological-assets-disclosure-template"),
        )
        .route(
            "/investment-property/fair-value-model",
            published("investment-property-fair-value-model"),
        )
        .route(
            "/investment-property/cost-model",
            published("investment-property-cost-model"),
        )
        .route(
            "/investment-property/transfer",
            published("investment-property-transfer"),
        )
        .route(
            "/investment-property/yields",
            published("investment-property-yields"),
        )
        .route(
            "/investment-property/fair-value-disclosure",
            published("investment-property-fair-value-disclosure"),
        )
        .with_state(state);
    // the endpoints that own records need a caller, so they are a separate mount, and they pass the tenancy gate on the
    // way in: a request naming a Book is refused unless the caller may open it. The calculators are not gated - they
    // hold no records, so there is nothing there for a Book to protect.
    match graph {
        Some(graph) => {
            // Each route family checks Book authority before reaching its replay cache.
            let legacy = tenancy_gate::guard(
                idempotency::guard(
                    records::router_without_book_security(graph.clone()),
                    graph.clone(),
                ),
                graph.clone(),
            );
            let security = records::book_security_router(graph, true);
            calculations.merge(pagination::guard(legacy.merge(security)))
        }
        None => calculations,
    }
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let mut body = json!({
        "status": "healthy",
        "engine": "rust",
        "calculators": state.calculators.len(),
    });
    // The on-device runtime answers whether the machine is ready to do bookkeeping, not just whether the process is up:
    // which profile it is running and how many of its members it could serve. Nothing is skipped, because every service
    // the profile names is answered by this engine rather than by a Python directory that may or may not be present.
    if let Ok(profile) = std::env::var("VIMBAI_LOCAL_PROFILE") {
        let members = std::env::var("VIMBAI_LOCAL_MEMBERS").unwrap_or_default();
        let served: Vec<&str> = members.split(',').filter(|name| !name.is_empty()).collect();
        let loaded = served.len();
        body["profile"] = json!(profile);
        // the prefixes by name, not only how many: a client that has to decide what to offer asks which, not how many
        body["services"] = json!(served);
        body["services_loaded"] = json!(loaded);
        body["services_skipped"] = json!(0);
        body["skipped"] = json!([]);
    }
    Json(body)
}

/// The request a calculator is given, from the body and the query string.
///
/// Most calculators take a JSON body, but the cost-accounting endpoints took their
/// arguments as query parameters (`POST /variance-analysis?standard_cost=900`), so a
/// client of those has no body to send. Rather than make the route a different
/// contract from the service it replaces, both are accepted: the body is the
/// request, and any query parameters fill in fields it does not mention.
fn merge_request(query: Option<&str>, body: Option<Value>) -> Value {
    let mut merged = match body {
        Some(Value::Object(map)) => map,
        Some(other) => return other,
        None => serde_json::Map::new(),
    };
    for (key, value) in url::form_urlencoded::parse(query.unwrap_or("").as_bytes()) {
        if merged.contains_key(key.as_ref()) {
            continue;
        }
        // query values arrive as text. A whole number becomes one; an amount with a fraction stays the text it was written as,
        // which every calculator reads, so that no digit is lost
        let filled = match value.parse::<i64>() {
            Ok(number) if value == number.to_string() => json!(number),
            _ => match value.as_ref() {
                "true" => json!(true),
                "false" => json!(false),
                _ => json!(value.as_ref()),
            },
        };
        merged.insert(key.into_owned(), filled);
    }
    Value::Object(merged)
}

async fn list(State(state): State<AppState>) -> impl IntoResponse {
    let names: Vec<&str> = state.calculators.keys().copied().collect();
    Json(json!({ "calculators": names }))
}

async fn run(
    State(state): State<AppState>,
    Path(name): Path<String>,
    RawQuery(query): RawQuery,
    body: Option<Json<Value>>,
) -> Response {
    let payload = merge_request(query.as_deref(), body.map(|Json(value)| value));
    match state.calculators.get(name.as_str()) {
        Some(calculator) => match calculator(&payload) {
            Ok(answer) => (StatusCode::OK, Json(answer)).into_response(),
            Err(message) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": message })),
            )
                .into_response(),
        },
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": format!("no calculator named {name}"),
                "calculators": state.calculators.keys().copied().collect::<Vec<_>>(),
            })),
        )
            .into_response(),
    }
}

/// Some calculations only ever had a Python entry point: they take a JSON string and
/// return one. These adapters put the same maths behind the HTTP calculator registry,
/// so the two front ends cannot drift apart.
fn via_seam(
    calculate: fn(&str) -> Result<String, String>,
    payload: &Value,
) -> Result<Value, String> {
    let rendered = calculate(&payload.to_string())?;
    serde_json::from_str(&rendered).map_err(|error| error.to_string())
}

fn via_seam_today(
    calculate: fn(&str, &str) -> Result<String, String>,
    payload: &Value,
) -> Result<Value, String> {
    let rendered = calculate(&payload.to_string(), &today())?;
    serde_json::from_str(&rendered).map_err(|error| error.to_string())
}

/// The going concern check, dated today unless the caller says otherwise.
fn going_concern(payload: &Value) -> Result<Value, String> {
    assurance::going_concern_from_json(&dated(payload, "assessment_date"))
}

/// The same question, with today in that field when the caller sent no date.
fn dated(payload: &Value, field: &str) -> Value {
    let mut asked = payload.clone();
    if let Some(fields) = asked.as_object_mut() {
        let date = fields.entry(field).or_insert(Value::Null);
        if date.is_null() {
            *date = Value::String(today());
        }
    }
    asked
}

/// This moment, as the clock of this computer has it.
pub(crate) fn moment_now() -> Result<common::temporal::Instant, store::StoreError> {
    common::clock::unix_microseconds()
        .and_then(|now| common::temporal::Instant::from_unix_microseconds(now).ok())
        .ok_or_else(|| store::StoreError::Graph("the clock of this computer gives no day".into()))
}

/// The day it is for a Book, by its own time zone.
pub(crate) fn book_day(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
) -> Result<String, store::StoreError> {
    let day = vimbai_books::configuration::time_zone::day_at(graph, scope, moment_now()?)?;
    Ok(day.to_string())
}

/// Today as an ISO date, for the seams that date their own defaults.
pub fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}
fn to_value<T: serde::Serialize>(output: &T) -> Result<Value, String> {
    serde_json::to_value(output).map_err(|error| error.to_string())
}

#[cfg(test)]
mod typed_adapters {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn margin_of_safety_takes_the_service_field_names() {
        let out = calculate(
            "margin-of-safety",
            json!({
                "current_output": 1000.0,
                "current_revenue": 50000.0,
                "break_even_output": 800.0,
                "break_even_revenue": 40000.0
            }),
        );
        assert!(out.is_object());
        assert_eq!(out["margin_of_safety_units"], json!("200.00"));
    }

    #[test]
    fn payroll_accounting_processes_a_payslip_run_exactly() {
        let out = calculate(
            "payroll-accounting-process",
            json!({
                "company_id": "c-1",
                "period": "2026-11",
                "employer_pension_rate": "0.07",
                "employer_nassa_rate": "0.03",
                "employees": [
                    {"employee_id": "e-1", "employee_name": "Sam", "gross_salary": "10000.00",
                     "paye_rate": 0.25, "nassa_rate": 0.03, "pension_rate": 0.05,
                     "medical_aid": "300.00", "other_deductions": "200.00"},
                    {"employee_id": "e-2", "employee_name": "Ada", "gross_salary": "6000.00",
                     "paye_rate": 0.2, "nassa_rate": 0.0, "pension_rate": 0.0}
                ]
            }),
        );
        assert_eq!(out["employee_count"], json!(2));
        assert_eq!(out["total_gross"], json!("16000.00"));
        assert_eq!(out["total_paye"], json!("3700.00"));
        // a rate of zero is a rate, not a missing field
        assert_eq!(out["total_nassa"], json!("300.00"));
        assert_eq!(out["total_cost_to_company"], json!("17600.00"));
        // nine lines, and they balance: other deductions are money held for somebody else, so they are
        // credited rather than dropping out of the journal
        assert_eq!(out["journal_entries"].as_array().map(Vec::len), Some(9));
        let lines = out["journal_entries"].as_array().expect("lines");
        let side = |key: &str| {
            let amounts: Vec<common::Money> = lines
                .iter()
                .map(|line| common::Money::from_json(&line[key]).expect("an amount"))
                .collect();
            common::Money::sum(&amounts)
        };
        assert_eq!(side("debit"), side("credit"));
        assert!(!side("debit").is_zero());
    }

    #[test]
    fn pay_partners_and_pensions_are_reachable_with_the_callers_rates() {
        let out = calculate(
            "payroll-run",
            json!({"employees": [{"employee_id": "e-1", "gross_pay": "1000.00"}],
                   "taxes": [{"name": "PAYE", "rate": "0.2"}]}),
        );
        assert_eq!(out["total_net"], json!("800.00"));
        let out = calculate(
            "payroll-taxes",
            json!({"gross_wages": "1000.00", "taxes": [
                {"name": "NSSA", "rate": "0.045", "earnings_limit": "700", "paid_by": "employer"}]}),
        );
        assert_eq!(out["total_employer_charges"], json!("31.50"));

        for address in ["partnership-goodwill", "partnership-sale-goodwill"] {
            let entry = calculators()[address];
            let asked = json!({"company_id": "c-1", "avg_profit": "150",
                "partners": [{"partner_id": "p1", "capital": "1000", "share_pct": "100"}]});
            assert!(entry(&asked).is_err(), "{address}");
            let mut sent = asked;
            sent["rate"] = json!("0.1");
            sent["years"] = json!("2.5");
            assert_eq!(
                entry(&sent).expect("goodwill")["total_goodwill"],
                json!("125.00")
            );
        }
        for address in ["pension", "pension-accounting-calculate"] {
            let mut plan = json!({"company_id": "c-1", "fiscal_year": 2026, "expected_return": "48",
                "obligation_beginning": "1000", "plan_assets_beginning": "800"});
            assert_eq!(
                calculate(address, plan.clone())["actual_return_missing"],
                json!(true)
            );
            plan["actual_return"] = json!("0");
            let out = calculate(address, plan);
            assert_eq!(out["plan_assets_end"], json!("800.00"), "{address}");
            assert_eq!(out["remeasurements"], json!("48.00"), "{address}");
        }
    }

    #[test]
    fn payroll_accounting_refuses_an_amount_it_cannot_read() {
        let registry = calculators();
        let entry = registry
            .get("payroll-accounting-process")
            .expect("registered");
        let error = entry(&json!({
            "company_id": "c-1",
            "period": "2026-11",
            "employees": [{"gross_salary": "not a number"}]
        }))
        .expect_err("an unreadable amount is refused");
        assert!(error.contains("invalid request"), "{error}");
    }

    #[test]
    fn business_valuation_answers_all_five_endpoints() {
        let company = json!({
            "company_id": "c-1", "company_name": "Vimbai", "fiscal_year_end": "2026-12-31",
            "revenue": "5000000", "ebitda": "1000000", "ebit": "800000", "net_income": "500000",
            "total_assets": "9000000", "total_equity": "4000000", "total_debt": "2000000",
            "cash": "500000", "shares_outstanding": "1000000", "share_price": "12.50",
            "dividend_per_share": "0.80"
        });
        let out = calculate(
            "business-valuation",
            json!({
                "company": company,
                "dcf_inputs": {
                    "projection_years": 5, "base_revenue": "5000000", "revenue_cagr": 0.1,
                    "ebitda_margin": 0.2, "depreciation_rate": 0.03, "capex_rate": 0.04,
                    "tax_rate": 0.25, "discount_rate": 0.1, "terminal_growth_rate": 0.03,
                    "net_debt": "1500000"
                }
            }),
        );
        assert!(out["dcf_valuation"]["equity_value"].is_string());
        // the return and the growth of the dividends come from the caller, and nobody made them up
        assert!(out["dividend_discount_valuation"].is_null());
        assert_eq!(
            out["missing_figures"],
            json!(["comparables", "required_return", "dividend_growth_rate"])
        );
        // the surface stamps the date a stored valuation would have supplied itself
        assert!(out["valuation_date"]
            .as_str()
            .map(|date| date.len() == 10)
            .unwrap_or(false));

        let wacc = calculate(
            "business-valuation-wacc",
            json!({"market_cap": "6000000", "total_debt": "2000000",
                   "cost_of_equity": 0.12, "cost_of_debt": 0.08, "tax_rate": 0.25}),
        );
        assert_eq!(wacc["equity_weight"], json!("0.750000"));

        let capm = calculate(
            "business-valuation-capm",
            json!({"risk_free_rate": 0.05, "market_return": 0.12, "beta": 1.2}),
        );
        assert_eq!(capm["cost_of_equity"], json!("0.134000"));

        let precedent = calculate(
            "business-valuation-precedent-transaction",
            json!({"transaction_price": "45000000", "target_ebitda": "5000000",
                   "target_revenue": "30000000", "premium_paid": 0.25}),
        );
        assert_eq!(precedent["implied_ev_ebitda"], json!("9.0000"));

        let book = calculate(
            "business-valuation-book-value",
            json!({"total_assets": "9000000", "intangible_assets": "1000000",
                   "total_liabilities": "5000000", "preferred_equity": "500000",
                   "minority_interests": "250000"}),
        );
        assert_eq!(book["tangible_book_value"], json!("3000000.00"));
    }

    #[test]
    fn financial_statements_prepare_answers_with_nested_statements() {
        let out = calculate(
            "financial-statements-prepare",
            json!({
                "company_id": "c-1",
                "period": "2026",
                "balance_sheet": {
                    "current_assets": "400000", "non_current_assets": "600000",
                    "current_liabilities": "200000", "non_current_liabilities": "300000",
                    "inventory": "100000"
                },
                "income_statement": {
                    "revenue": "1000000", "net_income": "150000",
                    "ebitda": "260000", "depreciation": "60000", "cogs": "600000"
                }
            }),
        );
        assert_eq!(
            out["statements"]["income_statement"]["ebit"],
            json!("200000.00")
        );
        assert_eq!(out["key_ratios"]["gross_margin"], json!("40.00"));
        assert_eq!(out["financial_health_score"], json!("93.50"));
        assert!(out["recommendations"].as_array().map(Vec::len) == Some(0));

        let huge = calculate(
            "financial-statements-prepare",
            json!({
                "company_id": "c-1",
                "period": "2026",
                "balance_sheet": {
                    "current_assets": "123456789012345678901.55",
                    "current_liabilities": "123456789012345678901.55",
                    "non_current_assets": 0, "non_current_liabilities": 0
                }
            }),
        );
        assert_eq!(
            huge["statements"]["balance_sheet"]["total_assets"],
            json!("123456789012345678901.55")
        );
        assert_eq!(huge["key_ratios"]["current_ratio"], json!("1.00"));
    }

    #[test]
    fn the_ratio_and_statement_calculators_have_addresses() {
        let income = calculate(
            "income-statement-prepare",
            json!({ "revenue": 100, "cost_of_goods_sold": 60, "operating_expenses": 20, "tax_rate": 0.25 }),
        );
        assert_eq!(income["net_income"], "15.00");
        let company = json!({
            "current_assets": 5, "current_liabilities": 3, "inventory": 1, "cash": 1, "accounts_receivable": 2,
            "accounts_payable": 1, "revenue": 12, "cost_of_goods_sold": 9
        });
        let working = calculate("working-capital-analyze", company.clone());
        assert_eq!(working["metrics"]["working_capital"], "2.00");
        let finance = calculate("working-capital-finance", company);
        assert_eq!(finance["financing_need"], "0.00");
        let sold = calculate(
            "working-capital-factoring",
            json!({ "invoice_amount": 100_000, "advance_rate": 0.8, "factor_fee_rate": 0.02, "discount_rate": 0.01 }),
        );
        assert_eq!(sold["effective_annual_rate"], "23.70");
        let days = calculate(
            "working-capital-optimize",
            json!({ "accounts_receivable": 1, "accounts_payable": 1, "inventory": 1, "revenue": 5, "purchases": 5, "cogs": 5 }),
        );
        assert_eq!(days["dso"], "73.0");
        let example = calculate("comparative-statements-example", json!({}));
        assert_eq!(example["synthetic"], true);
        let years = calculate(
            "comparative-statements-analyze",
            json!({ "periods": example["periods"] }),
        );
        assert_eq!(years["horizontal_analysis"][0]["change"], "500000.00");
        let line = calculate(
            "comparative-statements-horizontal",
            json!({ "current_value": 5, "prior_value": 4 }),
        );
        assert_eq!(line["percentage_change"], "25.00");
        let trend = calculate(
            "comparative-statements-trend",
            json!({ "values": [100, 121], "periods": ["a", "b"] }),
        );
        assert_eq!(trend["average_growth"], "21.00");
        let variance = calculate(
            "comparative-statements-variance",
            json!({ "items": ["Sales"], "budgeted": [5], "actual": [6] }),
        );
        assert_eq!(variance["total_favorable_variance"], "1.00");
        let dashboard = calculate("management-dashboard-generate", json!({ "metrics": [] }));
        assert!(dashboard["dashboard_date"].is_string());
    }

    #[test]
    fn ifrs_15_answers_all_six_endpoints() {
        let recognized = calculate(
            "ifrs-15-recognize",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-12-31",
                "contracts": [{
                    "contract_id": "K1", "customer_id": "cust-1",
                    "performance_obligation_ids": ["po1", "po2"],
                    "transaction_price": "100000"
                }],
                "performance_obligations": [
                    {"obligation_id": "po1", "description": "Licence",
                     "obligation_type": "point_in_time", "standalone_selling_price": "60000"},
                    {"obligation_id": "po2", "description": "Installation",
                     "obligation_type": "over_time", "standalone_selling_price": "40000"}
                ],
                "actual_progress": [["po1", 1.0], ["po2", 0.4]]
            }),
        );
        assert_eq!(recognized["total_revenue_recognized"], json!("76000.00"));
        assert_eq!(
            recognized["step3_allocations"][0]["allocations"][1][1],
            json!("40000.00")
        );

        let variable = calculate(
            "ifrs-15-variable-consideration",
            json!({"contract_id": "K1", "variable_type": "royalty",
                   "expected_value": "50000", "most_likely_amount": "10",
                   "constraint_applied": 1}),
        );
        assert_eq!(variable["constrained_estimate"], json!("50000.00"));

        let ssp = calculate(
            "ifrs-15-standalone-selling-price",
            json!({"obligation_id": "po1", "observable_price": "55000",
                   "adjusted_market_assessment": "60000", "expected_cost_plus_margin": "48000",
                   "allocation_percentage": 60.0, "transaction_price": "100000"}),
        );
        assert_eq!(ssp["allocated_transaction_price"], json!("60000.00"));

        let progress = calculate(
            "ifrs-15-progress-measurement",
            json!({"obligation_id": "road", "method": "output_methods",
                   "units_delivered": 30.0, "total_units": 120.0, "costs_incurred": "0",
                   "total_estimated_costs": "0", "resources_consumed": 0.0,
                   "total_resources": 0.0}),
        );
        assert_eq!(progress["progress_percentage"], json!("25.00"));

        let option = calculate(
            "ifrs-15-customer-options",
            json!({"option_type": "future_purchase", "has_material_right": true,
                   "standalone_selling_price": "1200", "discount_rate": 0.2, "years_to_exercise": 1,
                   "expected_exercise": 60.0}),
        );
        assert_eq!(option["present_value"], json!("1000.00"));

        let modification = calculate(
            "ifrs-15-modification",
            json!({"original_contract_id": "K1", "modification_type": "price_change",
                   "original_price": "100000", "new_price": "120000",
                   "original_progress": 0.4,
                   "remaining_goods_distinct": false, "modification_date": "2026-05-01"}),
        );
        assert_eq!(modification["additional_revenue"], json!("8000.00"));
    }

    #[test]
    fn ifrs_2_answers_all_five_endpoints() {
        let out = calculate(
            "ifrs-2-calculate",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-12-31",
                "equity_settled_grants": [{
                    "option_id": "E1", "grant_date": "2024-01-01",
                    "number_of_options": 10000, "exercise_price": "5.00",
                    "fair_value_per_option": "2.00", "vesting_period_years": 4,
                    "vesting_conditions": [{
                        "condition_id": "vc", "condition_type": "service",
                        "description": "service", "target_value": 1.0,
                        "probability_assessment": 0.9, "probability_weight": 0.9
                    }]
                }],
                "share_price_at_reporting": "10.00"
            }),
        );
        assert_eq!(out["equity_settled_expense"], json!("4500.00"));
        assert_eq!(
            out["equity_settled_vesting"][0]["options_expected_to_vest"],
            json!(9000)
        );

        let fair = calculate(
            "ifrs-2-fair-value-equity-instruments",
            json!({"option_type": "call", "spot_price": "100", "exercise_price": "90",
                   "time_to_expiry": 2.0, "risk_free_rate": 0.05, "volatility": 0.25,
                   "dividend_yield": 0.0}),
        );
        assert_eq!(fair["adjustment_applied"], json!("1.0000"));
        assert_eq!(fair["calculated_fair_value"], json!("24.0697"));

        let perf = calculate(
            "ifrs-2-performance-condition",
            json!({"condition_type": "EPS_growth", "target_metric": 100.0,
                   "current_metric": 60.0, "measurement_period": 1.0}),
        );
        assert_eq!(perf["expected_achievement_probability"], json!("0.6000"));

        let modification = calculate(
            "ifrs-2-modification",
            json!({"original_grant_date": "2024-01-01", "original_fair_value": "5.00",
                   "original_options": 10000, "modification_date": "2026-01-01",
                   "new_fair_value": "6.00", "new_options": 10000, "new_vesting_period": 2,
                   "years_elapsed": 5, "cumulative_expense_original": "1.00"}),
        );
        assert_eq!(modification["catch_up_expense"], json!("59999.00"));

        let group = calculate(
            "ifrs-2-group-transaction",
            json!({"parent_equity_settled": "0", "parent_cash_settled": "100000",
                   "non_controlling_interests": "50000",
                   "nci_percentage": 5, "transaction_type": "cash_for_equity"}),
        );
        assert_eq!(group["nci_impact"], json!("5000.00"));
        assert_eq!(group["financial_statement_impact"], json!("liability"));
    }

    #[test]
    fn ifrs_9_answers_all_six_endpoints() {
        let out = calculate(
            "ifrs-9-classify",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-12-31",
                "financial_assets": [{
                    "asset_id": "A1", "asset_name": "Loan", "asset_type": "debt",
                    "category": "amortized_cost", "carrying_amount": "1000000",
                    "effective_interest_rate": 0.05, "expected_credit_loss_stage": 1
                }],
                "base_pdg": 0.01, "base_lgd": 0.45
            }),
        );
        assert_eq!(out["total_ecl"], json!("4500.00"));
        assert_eq!(out["total_amortized_cost"], json!("995500.00"));

        let sppi = calculate(
            "ifrs-9-sppi-test",
            json!({"instrument_type": "structured", "principal_amount": "1000000",
                   "interest_type": "contingent", "contingency_feature": "credit_sensitive",
                   "notional_linked": true}),
        );
        assert_eq!(sppi["sppi_test_passed"], json!(false));
        assert_eq!(sppi["failed_criteria"].as_array().map(Vec::len), Some(3));

        let model = calculate(
            "ifrs-9-business-model",
            json!({"holding_purpose": "collect_and_sell", "sales_frequency": "occasional",
                   "sales_proceeds": "200000", "total_income": "1000000"}),
        );
        assert_eq!(model["measurement_basis"], json!("FVOCI"));
        assert_eq!(model["sales_proceeds_ratio"], json!("0.2000"));

        let general = calculate(
            "ifrs-9-ecl-general",
            json!({"exposure_at_default": "1000000", "probability_of_default": 0.02,
                   "loss_given_default": 0.45, "discount_rate": 0.05,
                   "time_to_default_years": 3.0}),
        );
        assert_eq!(general["undiscounted_ecl"], json!("9000.00"));

        let simplified = calculate(
            "ifrs-9-ecl-simplified",
            json!({"trade_receivables_ageing": [["current", "500000"], ["90_days", "100000"]],
                   "historical_loss_rates": [["current", 0.005], ["90_days", 0.01]],
                   "forward_looking_adjustment": 0.2}),
        );
        assert_eq!(simplified["total_ecl"], json!("4200.00"));
        assert_eq!(simplified["age_breakdown"][1]["loss_rate"], json!("0.01"));

        let hedge = calculate(
            "ifrs-9-hedge-effectiveness",
            json!({"hedge_type": "cash_flow", "hypothetical_derivative": "1000000",
                   "actual_hedge_instrument": "900000", "regression_correlation": 0.85}),
        );
        assert_eq!(hedge["hedge_ratio"], json!("0.9000"));
        assert_eq!(hedge["rebalancing_required"], json!(true));
    }

    #[test]
    fn ifrs_16_and_the_interim_report_are_reachable() {
        let lease = json!({"lease_id": "L1", "lease_term_years": 1, "payment_frequency": "annual",
                           "payment_amount": "1100", "discount_rate": "0.1"});
        let measured = calculate("ifrs-16-calculate", json!({"leases": [lease]}));
        assert_eq!(measured["total_lease_liability"], json!("1000.00"));
        let schedule = calculate(
            "ifrs-16-lease-liability",
            json!({"payment_amount": "1100", "number_of_payments": 1, "discount_rate": "0.1",
                   "payment_frequency": "annual"}),
        );
        assert_eq!(schedule["total_interest"], json!("100.00"));
        let extended = calculate(
            "ifrs-16-renewal-options",
            json!({"renewal_option_years": 3, "market_rent_annual": "100",
                   "current_rent_annual": "80", "economic_incentives": "moderate",
                   "business_use_intent": "continue"}),
        );
        assert_eq!(extended["recommended_lease_term_extension"], json!(3));
        let variable = calculate(
            "ifrs-16-variable-lease-payments",
            json!({"lease_id": "L1", "variable_payment_type": "usage_based", "base_amount": "2",
                   "usage_measure": "3"}),
        );
        assert_eq!(variable["variable_lease_payment"], json!("6.00"));
        let sold = calculate(
            "ifrs-16-sale-leaseback",
            json!({"sale_price": "100", "carrying_amount": "60", "fair_value": "100",
                   "lease_payment": "50", "lease_term": 1, "discount_rate": "0",
                   "payment_frequency": "annual", "transfer_is_sale": true}),
        );
        assert_eq!(sold["gain_recognized_immediately"], json!("20.00"));
        let interim = calculate(
            "interim-reporting-prepare",
            json!({"company_id": "c-1", "income": {"revenue": "10", "cost_of_sales": "4"}}),
        );
        assert_eq!(interim["revenue"]["gross_profit"], json!("6.00"));
    }

    #[test]
    fn corporate_event_capabilities_are_reachable() {
        let deal = calculate(
            "deal-structuring-structure",
            json!({"deal_id": "D1", "target_id": "T1", "total_value": "1000.00",
                   "seller_preference": "stock", "earnout_required": true,
                   "escrow_percentage": 0.05, "deal_date": "2026-11-03"}),
        );
        assert_eq!(
            deal["structure_options"][1]["upfront_payment"],
            json!("800.00")
        );
        assert_eq!(
            deal["recommended_structure"]["structure_type"],
            json!("Share Exchange")
        );
        assert_eq!(deal["deal_date"], json!("2026-11-03"));

        let post = calculate(
            "post-merger-track",
            json!({"deal_id": "D1", "synergies_achieved": "75", "synergies_target": "100",
                   "integration_costs_actual": "55", "integration_costs_budget": "40",
                   "days_since_close": 45, "status_date": "2026-11-03",
                   "milestones": [{"milestone_id": "M1", "status": "Completed",
                                   "completion_percentage": 100.0}]}),
        );
        assert_eq!(post["synergy_performance"]["variance"], json!("-25.00"));
        assert_eq!(post["overall_status"], json!("Red"));

        let synergy = calculate(
            "synergy-analysis-analyze",
            json!({"deal_id": "D1", "integration_costs": "150",
                   "cost_of_capital": 0.09,
                   "synergies": [{"category": "cost", "annual_value": "200",
                                  "probability": 0.8, "timing_months": 6.0}]}),
        );
        assert_eq!(
            synergy["synergy_summary"]["cost_synergies"],
            json!("160.00")
        );
        assert_eq!(synergy["pv_integration_costs"], json!("165.00"));
    }

    #[test]
    fn the_new_cost_calculators_are_reachable() {
        for (name, asked, field, answer) in [
            (
                "margin-of-safety-from-data",
                json!({"selling_price": 10, "fixed_costs": 100, "variable_cost_per_unit": 12,
                "expected_sales_units": 5}),
                "risk_level",
                "high",
            ),
            (
                "margin-of-safety-target-sales",
                json!({"break_even_revenue": 80, "target_mos_percentage": 20}),
                "required_revenue",
                "100.00",
            ),
            (
                "equivalent-units-calculate",
                json!({"method": "fifo", "units_completed": 10, "beginning_wip_units": 10,
                "beginning_wip_completion_materials": 1, "beginning_wip_completion_conversion": "0.5", "ending_wip_units": 0,
                "ending_wip_completion_materials": 0, "ending_wip_completion_conversion": 0, "materials_cost_beginning": 40,
                "materials_cost_added": 0, "conversion_cost_beginning": 10, "conversion_cost_added": 10}),
                "cost_of_completed",
                "60.00",
            ),
            (
                "make-or-buy-analyze",
                json!({"annual_volume": 1, "make_costs": {"direct_materials": 1, "direct_labour": 1,
                "variable_overhead": 1}, "buy_costs": {"unit_purchase_price": 4}}),
                "recommendation",
                "MAKE",
            ),
            (
                "lifecycle-cost-calculate",
                json!({"asset_name": "a", "phases": [{"phase": "buy", "one_time_cost": 5}]}),
                "total_lifecycle_cost",
                "5.00",
            ),
            (
                "material-variance-analyze",
                json!({"standard_price": 5, "actual_price": 6, "standard_quantity": 10,
                "actual_quantity": 12}),
                "price_variance",
                "-12.00",
            ),
            (
                "material-variance-several",
                json!({"materials": []}),
                "total_variance",
                "0.00",
            ),
            (
                "overhead-variance-analyze",
                json!({"budgeted_overhead": 100, "actual_overhead": 90, "budgeted_base_units": 10,
                "actual_base_units": 10}),
                "total_variance",
                "10.00",
            ),
            (
                "overhead-variance-over-or-under",
                json!({"overhead_absorbed": 5, "actual_overhead": 6}),
                "status",
                "under_absorbed",
            ),
            (
                "overhead-variance-capacity",
                json!({"absorption_rate": 5, "budgeted_capacity": 10, "actual_capacity": 8}),
                "capacity_variance",
                "-10.00",
            ),
            (
                "overhead-variance-treatment",
                json!({"over_absorption": 5, "write_off_to_costing": false}),
                "net_variance",
                "5.00",
            ),
            (
                "total-production-cost-calculate",
                json!({"direct_materials": 1, "direct_labor": 1, "units_produced": 2}),
                "cost_per_unit",
                "1.0000",
            ),
            (
                "labour-variance-analyze",
                json!({"standard_rate": 10, "actual_rate": 12, "standard_hours": 5, "actual_hours": 5}),
                "rate_variance",
                "-10.00",
            ),
            (
                "labour-variance-departments",
                json!({"departments": [{"department": "a", "standard_rate": 10, "actual_rate": 12,
                "standard_hours": 5, "actual_hours": 5, "standard_output": 1, "actual_output": 1}]}),
                "total_rate_variance",
                "10.00",
            ),
            (
                "sales-variance-analyze",
                json!({"items": [{"product": "a", "budgeted_price": 10, "actual_price": 12,
                "budgeted_volume": 100, "actual_volume": 90}]}),
                "total_sales_price_variance",
                "180.00",
            ),
            (
                "sales-variance-contribution",
                json!({"products": [{"product": "a", "budgeted_volume": 100, "actual_volume": 120,
                "budgeted_price": 10, "budgeted_cost": 6}]}),
                "volume_variance",
                "80.00",
            ),
        ] {
            assert_eq!(calculate(name, asked)[field], json!(answer), "{name}");
        }
        let compared = calculate(
            "lifecycle-cost-compare",
            json!({"discount_rate": 0, "models": []}),
        );
        assert_eq!(compared["lowest_cost_model"], Value::Null);
        let shared = calculate(
            "overhead-apportionment-batch",
            json!({"period": "2026-01", "overheads": [], "cost_centre_data": []}),
        );
        assert_eq!(shared["apportionments"], json!([]));
    }

    #[test]
    fn projects_risk_and_time_are_reachable() {
        let budget = calculate(
            "capital-budgeting-analyze",
            json!({"cost_of_capital": 0.1, "capital_budget_limit": 100, "projects": [
                {"id": "a", "initial_investment": 100, "cash_flows": [121]},
                {"id": "b", "initial_investment": 100, "cash_flows": [132]}]}),
        );
        assert_eq!(budget["optimal_portfolio"], json!(["b"]));
        let risk = calculate(
            "risk-return-analyze",
            json!({"benchmark_return": 0.1, "risk_free_rate": 0, "assets": [{"id": "a", "beta": 1}],
                   "returns_data": [["0.1", "0.3"]]}),
        );
        assert_eq!(risk["portfolio_risk"], json!("0.1000"));
        for (name, asked, field, answer) in [
            (
                "future-value",
                json!({"principal": 100, "rate": 0.1, "years": 2}),
                "future_value",
                "121.00",
            ),
            (
                "present-value",
                json!({"future_value": 121, "rate": 0.1, "years": 2}),
                "present_value",
                "100.00",
            ),
            (
                "simple-interest",
                json!({"principal": 100, "rate": 0.1, "years": 2}),
                "total_amount",
                "120.00",
            ),
            (
                "effective-rate",
                json!({"nominal_rate": 0.2, "compounding_per_year": 2}),
                "effective_annual_rate",
                "0.210000",
            ),
            (
                "annuity",
                json!({"payment": 121, "rate": 0.1, "years": 2}),
                "present_value_annuity",
                "210.00",
            ),
            (
                "loan-repayment",
                json!({"principal": 210, "rate": 0.1, "years": 2}),
                "annual_repayment",
                "121.00",
            ),
            (
                "cash-flows",
                json!({"cash_flows": [110, 121], "rate": 0.1}),
                "total_present_value",
                "200.00",
            ),
            (
                "perpetuity",
                json!({"annual_cash_flow": 10, "rate": 0.1}),
                "present_value",
                "100.00",
            ),
        ] {
            assert_eq!(
                calculate(&format!("time-value-{name}"), asked)[field],
                json!(answer),
                "{name}"
            );
        }
    }

    #[test]
    fn merger_valuation_is_reachable_and_exact() {
        let out = calculate(
            "merger-valuation-value",
            json!({
                "acquirer_id": "ACQ", "target_id": "TGT",
                "acquirer_equity": "1000", "target_equity": "400",
                "acquirer_ebitda": "150", "target_ebitda": "50",
                "acquirer_revenue": "900", "target_revenue": "300",
                "synergies_ebitda": "20", "acquirer_pe": 18.0, "target_pe": 12.0,
                "deal_premium": 0.25, "transaction_costs": "15", "integration_costs": "30"
            }),
        );
        assert_eq!(out["recommended_offer_price"], json!("500.00"));
        assert_eq!(out["total_deal_value"], json!("515.00"));
        assert_eq!(out["synergy_value"], json!("200.00"));
        assert_eq!(out["accretive_dilutive"], json!("Accretive"));

        // a figure that is not money is refused rather than read as zero
        let registry = calculators();
        let entry = registry.get("merger-valuation-value").expect("registered");
        let error = entry(&json!({"acquirer_id": "ACQ", "target_equity": "not money"}))
            .expect_err("refused");
        assert!(error.contains("invalid request"), "{error}");
    }

    #[test]
    fn budgeting_and_suspense_capabilities_are_reachable() {
        let scenarios = calculate(
            "scenario-budget-analyze",
            json!({"company_id": "acme", "base_revenue": "1000000",
                   "base_expenses": "800000", "worst_case_multiplier": 0.75,
                   "best_case_multiplier": 1.25, "worst_case_expense_multiplier": 0.9,
                   "best_case_expense_multiplier": 1.1}),
        );
        assert_eq!(scenarios["worst_case"]["profit"], json!("30000.00"));
        assert_eq!(
            scenarios["risk_assessment"],
            json!("Medium risk - wide range between scenarios")
        );

        let pnl = calculate(
            "profit-loss-prepare",
            json!({"company_id": "c1", "revenue": "900000", "other_income": "50000",
                   "cost_of_goods_sold": "540000", "operating_expenses": "120000",
                   "depreciation": "30000", "interest_expense": "20000",
                   "other_expenses": "5000", "tax_rate": 0.25}),
        );
        // 185000 from trading and 50000 of other income, less a quarter
        assert_eq!(pnl["net_income"], json!("176250.00"));
        assert_eq!(pnl["ebit"], json!("210000.00"));

        let compared = calculate(
            "profit-loss-compare",
            json!({"company_id": "c1", "revenue": "900000",
                   "cost_of_goods_sold": "540000", "operating_expenses": "120000",
                   "depreciation": "30000", "interest_expense": "20000",
                   "other_expenses": "5000", "tax_rate": 0.25,
                   "previous_revenue": "800000", "previous_net_income": "100000"}),
        );
        assert_eq!(compared["revenue_change_pct"], json!("12.50"));

        let suspense = calculate(
            "suspense-error-analyze",
            json!({"company_id": "c1", "period": "2026-11", "suspense_balance": "1000",
                   "errors": [{"error_type": "omission", "description": "d",
                               "amount": "150", "account_affected": "Sales"}]}),
        );
        assert_eq!(suspense["corrected_suspense_balance"], json!("850.00"));

        let kpis = calculate(
            "kpi-tracking-track",
            json!({"company_id": "C1", "reporting_period": "2026-10", "kpis": [
                {"kpi_id": "K1", "kpi_name": "Margin", "current_value": "32",
                 "target": "30", "previous_value": "28", "unit": "%"}
            ]}),
        );
        assert_eq!(kpis["kpi_summary"]["on_track"], json!(1));
        assert_eq!(kpis["kpi_analysis"][0]["achievement"], json!("106.67"));
    }

    #[test]
    fn arr_decision_answers_with_a_verdict() {
        let out = calculate("arr-decision", json!({"arr": 18.0, "target_return": 12.0}));
        assert_eq!(out["decision"], json!("Accept"));
    }

    #[test]
    fn discounted_payback_walks_the_cash_flows() {
        let out = calculate(
            "discounted-payback",
            json!({
                "initial_investment": 1000.0,
                "cash_flows": [400.0, 400.0, 400.0],
                "discount_rate": 0.1
            }),
        );
        assert!(out["discounted_payback_period"].is_null());
        assert_eq!(out["total_pv_of_cash_flows"], json!("994.74"));
    }

    #[test]
    fn treasury_analytics_parses_its_request() {
        let out = calculate(
            "treasury-analytics",
            json!({
                "company_id": "c-1",
                "total_cash": "250000",
                "monthly_inflow": "90000",
                "monthly_outflow": "60000",
                "short_term_debt": "40000",
                "total_debt": "120000",
                "investments": "50000",
                "fx_exposure": "10000"
            }),
        );
        assert!(out.is_object());
    }
}

fn whole(payload: &Value, key: &str) -> Result<i64, String> {
    let count = exact(payload, key)?;
    if count != count.truncate() {
        return Err(format!("{key} must be a whole number"));
    }
    count
        .to_fixed(0)
        .parse()
        .map_err(|_| format!("{key} is too large"))
}

/// An amount that has to be there, as a number or as text.
fn exact(payload: &Value, key: &str) -> Result<common::Money, String> {
    match payload.get(key) {
        None | Some(Value::Null) => Err(format!("{key} is required")),
        given => common::money::amount_of(given).map_err(|why| format!("{key}: {why}")),
    }
}

fn exact_list(payload: &Value, key: &str) -> Result<Vec<common::Money>, String> {
    let items = payload.get(key).and_then(Value::as_array);
    let items = items.ok_or_else(|| format!("{key} must be a list of numbers"))?;
    let read = |item| common::money::amount_of(Some(item)).map_err(|why| format!("{key}: {why}"));
    items.iter().map(read).collect()
}

fn profit_calculate(payload: &Value) -> Result<Value, String> {
    to_value(&performance_measures::profit::calculate(
        exact(payload, "revenue")?,
        exact(payload, "total_costs")?,
    ))
}

fn profit_from_cash_flow(payload: &Value) -> Result<Value, String> {
    to_value(&performance_measures::profit::from_cash_flow(
        exact(payload, "cash_inflows")?,
        exact(payload, "cash_outflows")?,
    ))
}

/// An empty year list reports zero rather than refusing, which is what the service does.
fn profit_average_profit(payload: &Value) -> Result<Value, String> {
    let profits = exact_list(payload, "annual_profits")?;
    Ok(serde_json::json!({
        "annual_profits": profits,
        "number_of_years": profits.len(),
        "average_profit": performance_measures::profit::average_profit(&profits).to_fixed(2),
    }))
}

fn profit_average_accounting_profit(payload: &Value) -> Result<Value, String> {
    match performance_measures::profit::average_accounting_profit(
        exact(payload, "total_revenues")?,
        exact(payload, "total_costs")?,
        whole(payload, "years")? as i32,
    ) {
        Some(output) => to_value(&output),
        None => Ok(serde_json::json!({"error": "Years must be positive"})),
    }
}

fn profit_net_profit(payload: &Value) -> Result<Value, String> {
    to_value(&performance_measures::profit::net_profit_after_tax(
        exact(payload, "revenue")?,
        exact(payload, "costs")?,
        exact(payload, "tax_rate")?,
    ))
}

fn profit_compare(payload: &Value) -> Result<Value, String> {
    to_value(&performance_measures::profit::compare_profits(
        exact(payload, "project_a_revenue")?,
        exact(payload, "project_a_costs")?,
        exact(payload, "project_b_revenue")?,
        exact(payload, "project_b_costs")?,
    ))
}

#[cfg(test)]
mod capital_adapters {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn arr_calculate_puts_the_return_at_forty_percent() {
        let out = calculate(
            "accounting-rate-return-calculate",
            json!({
                "initial_investment": 100000.0,
                "residual_value": 0.0,
                "total_profits": 60000.0,
                "years": 3
            }),
        );
        assert_eq!(out["average_annual_profit"], json!("20000.00"));
        assert_eq!(out["average_investment"], json!("50000.00"));
        assert_eq!(out["arr_percentage"], json!("40.00"));
        assert_eq!(out["arr_decimal"], json!("0.4000"));
    }

    #[test]
    fn a_project_with_no_profits_is_left_out_of_the_ranking() {
        let out = calculate(
            "accounting-rate-return-compare",
            json!({"projects": [
                {"name": "A", "initial_investment": 100000.0, "residual_value": 0.0, "annual_profits": [30000.0, 30000.0]},
                {"name": "B", "initial_investment": 50000.0, "residual_value": 0.0, "annual_profits": [20000.0, 20000.0]},
                {"name": "C", "initial_investment": 1000.0, "annual_profits": []}
            ]}),
        );
        let ranked = out["project_comparison"].as_array().unwrap();
        assert_eq!(ranked.len(), 2);
        assert_eq!(out["recommended_project"], json!("B"));
    }

    #[test]
    fn the_discount_factor_table_rounds_like_the_service() {
        let out = calculate(
            "discount-factor-table",
            json!({"base_rate": 0.1, "years": [1, 2]}),
        );
        assert_eq!(out["factors"][0]["discount_factor"], json!("0.909091"));
        assert_eq!(out["factors"][1]["discount_factor"], json!("0.826446"));
    }

    #[test]
    fn a_zero_rate_step_is_refused_rather_than_spinning() {
        let registry = calculators();
        let entry = registry.get("discount-factor-table-range").unwrap();
        let failure = entry(&json!({
            "rate_start": 0.05,
            "rate_end": 0.1,
            "rate_step": 0.0,
            "years": 2
        }));
        assert!(failure.is_err());
    }

    #[test]
    fn a_percentage_discount_factor_is_the_decimal_one() {
        let decimal = calculate(
            "discount-factor-calculate",
            json!({"rate": 0.1, "years": 5}),
        );
        let percent = calculate(
            "discount-factor-calculate-percent",
            json!({"rate_percent": 10.0, "years": 5}),
        );
        assert_eq!(decimal["discount_factor"], percent["discount_factor"]);
    }
}

#[cfg(test)]
mod marginal_adapters {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn contribution_per_unit_and_profit_from_product() {
        let out = calculate(
            "marginal-costing-contribution",
            json!({
                "product_id": "p-1",
                "selling_price": 100.0,
                "variable_cost_per_unit": 60.0,
                "units_sold": 500.0,
                "fixed_costs": 5000.0
            }),
        );
        assert_eq!(out["contribution_per_unit"], json!("40.00"));
        assert_eq!(out["contribution_margin_ratio"], json!("40.00"));
        assert_eq!(out["total_contribution"], json!("20000.00"));
        assert_eq!(out["profit_from_product"], json!("15000.00"));
    }

    #[test]
    fn forecast_profit_subtracts_the_fixed_costs_once() {
        let out = calculate(
            "marginal-costing-profit-forecast",
            json!({
                "selling_price": 250.0,
                "variable_cost_per_unit": 150.0,
                "fixed_costs": 40000.0,
                "expected_units": 800.0
            }),
        );
        assert_eq!(out["total_contribution"], json!("80000.00"));
        assert_eq!(out["forecast_profit"], json!("40000.00"));
    }

    #[test]
    fn a_zero_price_does_not_divide_by_zero() {
        let out = calculate(
            "marginal-costing-profit-forecast",
            json!({
                "selling_price": 0.0,
                "variable_cost_per_unit": 10.0,
                "fixed_costs": 100.0,
                "expected_units": 5.0
            }),
        );
        assert_eq!(out["contribution_margin_ratio"], Value::Null);
    }

    #[test]
    fn the_income_statement_breaks_variable_costs_down() {
        let out = calculate(
            "marginal-costing-income-statement",
            json!({
                "company_id": "c-1",
                "period": "2026-03",
                "sales_revenue": 100000.0,
                "variable_costs": {"materials": "30000", "labour": 20000.0},
                "fixed_costs": 20000.0
            }),
        );
        assert_eq!(out["total_variable_costs"], json!("50000.00"));
        assert_eq!(out["contribution"], json!("50000.00"));
        assert_eq!(out["profit"], json!("30000.00"));
        assert_eq!(
            out["variable_cost_breakdown"]["materials"],
            json!("30000.00")
        );
    }
}

/// The hedging services all take one request object, so the payload is parsed straight
/// into the request struct the port already expects. Every one of those structs defaults
/// its fields, which is how the services treat an omitted optional figure.
fn hedged<T>(payload: &Value, what: &str) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_value(payload.clone()).map_err(|error| format!("{what}: {error}"))
}

#[cfg(test)]
mod hedging_adapters {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn currency_hedging_reads_its_exposures() {
        let out = calculate(
            "currency-hedging-analyze",
            json!({
                "company_id": "c-1",
                "current_hedge_ratio": 0.4,
                "target_hedge_ratio": 0.8,
                "risk_aversion": 2.0,
                "exposures": [{
                    "currency_pair": "USD/ZWL",
                    "exposure_amount": 100000.0,
                    "spot_rate": 1.0,
                    "expected_rate": 1.05,
                    "volatility": 0.12
                }]
            }),
        );
        assert_eq!(out["exposure_analysis"].as_array().unwrap().len(), 1);
        assert!(out["portfolio_metrics"].is_object());
        assert!(!out["recommendations"].as_array().unwrap().is_empty());
    }

    #[test]
    fn a_commodity_hedge_reads_its_exposures() {
        let out = calculate(
            "commodity-hedging-analyze",
            json!({
                "company_id": "c-1",
                "hedge_ratio": 0.6,
                "budget_rate": {"copper": 9000.0},
                "exposures": [{
                    "commodity": "copper",
                    "exposure_type": "purchase",
                    "volume": 100.0,
                    "unit": "tonnes",
                    "current_price": 9500.0,
                    "budget_price": 9000.0,
                    "volatility": 0.2
                }]
            }),
        );
        assert_eq!(out["exposure_analysis"].as_array().unwrap().len(), 1);
        assert!(out["hedge_plan"].as_array().is_some());
        assert!(out["budget_impact"].is_object());
    }

    #[test]
    fn an_interest_rate_hedge_reads_its_debt_exposures() {
        let out = calculate(
            "interest-rate-hedging-analyze",
            json!({
                "company_id": "c-1",
                "total_debt": 5000000.0,
                "variable_debt": 2000000.0,
                "yield_curve_slope": 0.015,
                "rate_shock_scenarios": [-0.01, 0.01, 0.02],
                "exposures": [{
                    "debt_id": "d-1",
                    "principal": 2000000.0,
                    "current_rate": 0.09,
                    "rate_type": "variable",
                    "maturity_years": 3.0,
                    "reference_rate": "ZWL prime"
                }]
            }),
        );
        assert!(out["exposure_summary"].is_object());
        assert_eq!(out["sensitivity_analysis"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn a_futures_hedge_reads_its_positions() {
        let out = calculate(
            "futures-hedging-analyze",
            json!({
                "company_id": "c-1",
                "spot_exposure": 1000000.0,
                "target_hedge_ratio": 0.75,
                "basis_risk": 0.005,
                "positions": [{
                    "future_id": "f-1",
                    "contract_month": "2027-03",
                    "position_size": 10.0,
                    "entry_price": 1.0,
                    "current_price": 1.02,
                    "contract_size": 100000.0
                }]
            }),
        );
        assert_eq!(out["position_analysis"].as_array().unwrap().len(), 1);
        assert_eq!(out["optimal_hedge_ratio"], "0.7500");
    }

    #[test]
    fn a_cross_currency_swap_is_valued_per_swap() {
        let out = calculate(
            "cross-currency-swap-value",
            json!({
                "company_id": "c-1",
                "ois_rates": {"USD": 0.05},
                "fx_spot": {"USD/ZWL": 1.0},
                "swaps": [{
                    "swap_id": "s-1",
                    "notional_1": 1000000.0,
                    "currency_1": "USD",
                    "rate_1": 0.04,
                    "notional_2": 1000000.0,
                    "currency_2": "ZWL",
                    "rate_2": 0.09,
                    "tenor_years": 5.0,
                    "exchange_at_inception": false
                }]
            }),
        );
        assert_eq!(out["swap_valuations"].as_array().unwrap().len(), 1);
        assert!(out["currency_exposure"].is_object());
    }
}

fn multi_currency_convert(payload: &Value) -> Result<Value, String> {
    let request: treasury_fx::multi_currency::CurrencyConversionRequest =
        hedged(payload, "from_currency")?;
    // The service stamps the conversion with the wall clock unless the caller supplied one.
    let converted_at = request
        .conversion_date
        .clone()
        .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());
    treasury_fx::multi_currency::convert_less_spread(&request, &converted_at)
        .and_then(|answer| to_value(&answer))
}

fn multi_currency_hedge(payload: &Value) -> Result<Value, String> {
    let request: treasury_fx::multi_currency::HedgeRequest = hedged(payload, "exposure_amount")?;
    let hedge_id = format!("HEDGE-{}", chrono::Utc::now().format("%Y%m%d%H%M"));
    to_value(&treasury_fx::multi_currency::create_hedge(
        &request, &hedge_id,
    )?)
}

fn multi_currency_transaction(payload: &Value) -> Result<Value, String> {
    let request: treasury_fx::multi_currency::TransactionRequest =
        hedged(payload, "transaction_id")?;
    to_value(&treasury_fx::multi_currency::process_transaction(&request)?)
}

#[cfg(test)]
mod currency_adapters {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn a_going_concern_check_is_dated_today_unless_the_caller_says_otherwise() {
        let mut asked = json!({"company_id": "c-1", "financial_data": {
            "current_assets": 1, "current_liabilities": 1,
            "non_current_assets": 0, "non_current_liabilities": 0
        }});
        let out = calculate("going-concern-assess", asked.clone());
        assert_eq!(out["assessment_date"], json!(today()));
        asked["assessment_date"] = json!("2026-06-30");
        let out = calculate("going-concern-assess", asked);
        assert_eq!(out["assessment_date"], json!("2026-06-30"));
    }

    #[test]
    fn a_report_is_dated_today_unless_it_says_otherwise() {
        let out = calculate("financial-report-generate", json!({}));
        assert_eq!(out["report_date"], json!(today()));
        assert_eq!(out["report_status"], json!("Incomplete"));
        let asked = json!({"report_type": "aml", "prepared_on": "2026-11-02"});
        let out = calculate("regulatory-report-generate", asked);
        assert_eq!(out["submission_deadline"], json!("2026-12-02"));
        let out = calculate("annual-report-prepare", json!({"fiscal_year": "2026"}));
        assert_eq!(out["filing_deadlines"]["agm"], json!("2027-06-30"));
    }

    #[test]
    fn the_checks_of_the_advisers_have_an_address_and_a_date() {
        let out = calculate("transfer-pricing-analyze", json!({"transactions": []}));
        assert_eq!(out["analysis_date"], json!(today()));
        let fund = json!({"holdings": [{"shares": 1, "price": 5}]});
        let out = calculate("fund-management-analyze", fund);
        assert!(out["performance_metrics"]["fund_return"].is_null());
        let out = calculate("director-emoluments-analyze", json!({"directors": []}));
        assert_eq!(out["disclosure_compliant"], json!(false));
    }

    #[test]
    fn a_conversion_needs_a_rate_and_takes_the_spread_off_it() {
        let mut asked = json!({
            "company_id": "c-1",
            "amount": 1000.0,
            "from_currency": "USD",
            "to_currency": "EUR",
            "exchange_rate": "0.91"
        });
        let out = calculate("multi-currency-convert", asked.clone());
        // 0.91 less the flat 0.2 per cent spread
        assert_eq!(out["exchange_rate"], json!("0.91"));
        assert_eq!(out["converted_amount"], json!("908.18"));
        asked["exchange_rate"] = Value::Null;
        assert!(calculators()["multi-currency-convert"](&asked).is_err());
    }

    #[test]
    fn a_hedge_mints_its_own_identifier() {
        let out = calculate(
            "multi-currency-hedge",
            json!({
                "company_id": "c-1",
                "exposure_amount": 100000.0,
                "currency_pair": "USD/ZWL",
                "hedge_type": "forward",
                "tenor": 3,
                "notional": 100000.0,
                "strike_rate": "1.08"
            }),
        );
        assert!(out["hedge_id"].as_str().unwrap().starts_with("HEDGE-"));
        assert_eq!(out["strike_rate"], json!("1.08"));
        assert_eq!(out["premium"], Value::Null);
    }

    #[test]
    fn a_transaction_is_booked_in_the_currency_that_was_named() {
        let out = calculate(
            "multi-currency-transaction",
            json!({
                "company_id": "c-1",
                "transaction_id": "t-1",
                "amount": 5000.0,
                "currency": "ZWL",
                "transaction_type": "purchase",
                "functional_currency": "USD",
                "exchange_rate": "0.04"
            }),
        );
        assert_eq!(out["amount_in_functional"], json!("200.00"));
        assert_eq!(out["functional_currency"], json!("USD"));
        assert_eq!(out["fx_gain_loss"], json!("0.00"));
    }

    #[test]
    fn a_foreign_company_is_translated_at_its_doors() {
        let out = calculate(
            "foreign-currency-translation-translate",
            json!({
                "company_id": "c-1",
                "subsidiary": "Harare",
                "functional_currency": "USD",
                "presentation_currency": "ZWL",
                "closing_rate": 30.0,
                "avg_rate": 28.0,
                "historical_rate": 25.0,
                "goodwill": 0.0,
                "net_assets": [{"account": "cash", "amount": 1000.0, "is_monetary": true}],
                "income_statement": [{"account": "revenue", "amount": 500.0, "is_monetary": false}]
            }),
        );
        // 1,000 at 30, less the profit of 500 at 28 and the other 500 at 25
        assert_eq!(out["exchange_differences"], json!("3500.00"));
        assert_eq!(out["cumulative_translation_adjustment"], json!("3500.00"));
    }
}

#[cfg(test)]
mod asset_domain_doors {
    use super::*;
    use serde_json::json;

    fn calculate(name: &str, payload: Value) -> Value {
        let registry = calculators();
        let entry = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        entry(&payload).unwrap_or_else(|error| panic!("{name} failed: {error}"))
    }

    #[test]
    fn investment_property_answers_on_the_five_routes_the_service_published() {
        let fair_value = calculate(
            "investment-property-fair-value-model",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-10-31",
                "properties": [{"property_id": "P1", "property_name": "Block A",
                                "acquisition_cost": "800", "fair_value_last_reporting": "1000"}],
                "current_fair_values": {"P1": "1200"},
                "rental_income": "800",
                "direct_operating_expenses": "300"
            }),
        );
        assert_eq!(fair_value["accounting_model"], json!("fair_value"));
        assert_eq!(
            fair_value["total_fair_value_or_carrying_amount"],
            json!("1200.00")
        );
        assert_eq!(
            fair_value["fair_value_gain_loss_in_statement_of_profit_or_loss"],
            json!("200.00")
        );

        let cost = calculate(
            "investment-property-cost-model",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-10-31",
                "properties": [{"property_id": "P1", "property_name": "Block A",
                                "acquisition_cost": "100000", "accumulated_depreciation": "0"}],
                "depreciation_rate": 0.02
            }),
        );
        assert_eq!(
            cost["cost_model_depreciations"][0]["depreciation_for_period"],
            json!("2000.00")
        );

        let transfer = calculate(
            "investment-property-transfer",
            json!({
                "property_id": "P1", "reason_for_transfer": "let",
                "carrying_amount": "1000", "fair_value": "1500",
                "model_from": "owner_occupied", "model_to": "investment",
                "transfer_date": "2026-10-31"
            }),
        );
        assert_eq!(transfer["treatment"], json!("recognized in OCI"));

        let disclosure = calculate(
            "investment-property-fair-value-disclosure",
            json!({
                "properties": [{"property_id": "P1", "acquisition_cost": "900000",
                                "fair_value_last_reporting": "20000000", "fair_value_level": 3,
                                "valuation_technique": "Discounted cash flows"}],
                "current_fair_values": {}
            }),
        );
        assert_eq!(disclosure["level_3_count"], json!(1));
        assert_eq!(
            disclosure["valuation_technique"],
            json!("Discounted cash flows")
        );

        let yields = calculate(
            "investment-property-yields",
            json!({"rental_income_annual": "120000", "current_fair_value": "2000000",
                   "capitalization_rate": 6.0, "operating_expenses_annual": "36000"}),
        );
        assert_eq!(yields["gross_yield"], json!("6.00"));
        assert_eq!(yields["net_yield"], json!("4.20"));
    }

    #[test]
    fn biological_assets_answer_on_the_six_routes() {
        let measured = calculate(
            "biological-assets-measure",
            json!({
                "company_id": "c-1",
                "reporting_date": "2026-10-31",
                "assets": [{"asset_id": "A1", "asset_name": "Herd", "asset_category": "bearer_biological",
                            "quantity": "10", "unit": "head", "maturity_status": "mature",
                            "market_price_per_unit": "5000", "costs_to_sell_percentage": "0.05"}],
                "transformations": [],
                "harvests": [{"quantity_harvested": "500", "selling_price_per_unit": "12.50",
                              "costs_to_sell": "300"}]
            }),
        );
        assert_eq!(measured["total_biological_assets"], json!("47500.00"));
        assert_eq!(measured["harvested_amount"], json!("6250.00"));

        let level1 = calculate(
            "biological-assets-fair-value-level1",
            json!({"asset_quantity": "100", "quoted_price_per_unit": "12.50",
                   "costs_to_sell_percentage": 0.05}),
        );
        assert_eq!(level1["fair_value"], json!("1187.50"));

        let level2 = calculate(
            "biological-assets-fair-value-level2",
            json!({"asset_quantity": "10", "market_price_similar": "1000",
                   "adjustment_factor": 0.9, "costs_to_sell_percentage": 0.1}),
        );
        assert_eq!(level2["fair_value"], json!("8100.00"));

        let level3 = calculate(
            "biological-assets-fair-value-level3",
            json!({"present_value_fcfe": "90000", "terminal_value": "15000",
                   "costs_to_sell": "500", "discount_rate": 0.12}),
        );
        assert_eq!(level3["fair_value"], json!("104500.00"));

        let classified = calculate(
            "biological-assets-consumable-bearer-distinction",
            json!({"purpose": "sale"}),
        );
        assert_eq!(classified["classification"], json!("consumable"));

        let disclosure = calculate(
            "biological-assets-disclosure-template",
            json!({"assets": [{"asset_id": "A1", "asset_category": "bearer_biological",
                               "location": "Farm A", "quantity": "1", "fair_value_level": 3}],
                   "reporting_date": "2026-10-31"}),
        );
        assert_eq!(disclosure["level_3_assets"], json!(1));
    }

    #[test]
    fn disposal_account_answers_on_calculate_and_post() {
        let entry = calculate(
            "disposal-account-calculate",
            json!({
                "asset_id": "8f3c1d2e-1", "asset_name": "Van", "asset_code": "MV-1",
                "disposal_date": "2026-10-31", "reason": "sold",
                "original_cost": "50000", "accumulated_depreciation": "30000",
                "disposal_proceeds": "25000"
            }),
        );
        assert_eq!(entry["profit_on_disposal"], json!("5000.00"));
        assert_eq!(entry["net_book_value"], json!("20000.00"));

        let journal = calculate("disposal-account-post", entry);
        assert_eq!(journal["reference"], json!("DISP-8f3c1d2e"));
        assert_eq!(journal["entries"].as_array().unwrap().len(), 4);
        assert_eq!(journal["entries"][3]["account_code"], json!("7100"));
    }
}
