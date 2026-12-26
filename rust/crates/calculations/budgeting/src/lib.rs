#![forbid(unsafe_code)]
//! Budgeting math: preparation, monitoring, variance analysis and
//! forecasting.
//!
//! Ported from: budget-service (prepare, monitor, analyze,
//! variance-analysis, forecast, rolling-forecast),
//! master-budget-service, cash-budget-service,
//! capital-expenditure-budget-service, zero-based-budget-service and
//! flexible-budget-service.
//!
//! All functions are pure and storage-free; the Python services keep
//! their persistence (Neo4j, Book scoping) until the seam is wired.

pub mod budget;
pub mod capex;
pub mod cash;
pub mod flexible;
pub mod forecasting;
pub mod master;
pub mod zero_based;

use serde_json::Value;
use vimbai_common::money::amount_of;
use vimbai_common::Money;

/// The figure of that name, zero when it was not sent. One that cannot be read is refused by name.
fn figure(from: &Value, key: &str) -> Result<Money, String> {
    amount_of(from.get(key)).map_err(|why| format!("{key}: {why}"))
}

/// The text of that name, empty when it was not sent.
fn text(from: &Value, key: &str) -> String {
    let found = from.get(key).and_then(Value::as_str);
    found.unwrap_or_default().to_string()
}

/// So many hundredths.
fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

/// What a part is of the whole in per cent, zero when there is no whole.
fn percent_of(part: &Money, whole: &Money) -> Money {
    part.times(&Money::from_i64(100)).over(whole)
}

pub use budget::{
    analyze_budget_variance, detailed_variance_analysis, generate_forecast, monitor_budget,
    prepare_budget, rolling_forecast, BudgetItem, BudgetVarianceRequest, ForecastRequest,
    ForecastResult, MonitorResult, PrepareResult, Projection, RollingForecastResult,
    VarianceItemAnalysis, VarianceSummary,
};
pub use capex::{
    prepare_capex_budget, prepare_from_json, CapexProject, CapexResult, DeferredProject,
    FundedProject,
};
pub use cash::{
    prepare_cash_budget, CashBudgetPeriod, CashBudgetRequest, CashBudgetResult, CashFlowItem,
};
pub use flexible::{
    flex_budget, flex_multi_level, flex_variance_analysis, flexed_cost_per_unit, prepare_flexed,
    FlexMultiLevel, FlexReason, FlexVariance, FlexedPrepared,
};
pub use forecasting::{
    forecast_metric, ForecastRequest as MetricForecastRequest,
    ForecastResult as MetricForecastResult,
};
pub use master::{prepare_master_budget, MasterBudgetRequest, MasterBudgetResult};
pub use zero_based::{
    prepare_zero_based_budget, PrioritizedItem, ZeroBasedRequest, ZeroBasedResult,
};
