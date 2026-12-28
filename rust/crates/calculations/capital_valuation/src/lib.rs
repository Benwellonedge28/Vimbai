#![forbid(unsafe_code)]
//! What a company, a project or a deal is worth, in exact decimals.
//!
//! - an amount and a rate leave as text. A rate goes in as a part of one, 0.1 for a tenth, unless its name says `percent`;
//! - a figure nobody sent is never made up. What needs it is null, and its name is in `missing_figures`;
//! - nothing is divided by zero: there is no ratio then, which is not a ratio of zero;
//! - these are sums and not advice to buy, sell, lend or fund. Nothing is recorded and nothing is paid.
//!
//! Net present value and payback are answered by `vimbai_service_finance`, which discounts with `time_value` and finds a rate
//! with `irr` from here. A disposal is in `vimbai_group_accounting::divestiture`.

pub mod acquisition_financing;
pub mod allocation;
pub mod appraisal;
pub mod capital_budgeting;
pub mod capital_returns;
pub mod corporate_events;
pub mod growth;
pub mod interest_dates;
pub mod irr;
pub mod merger;
pub mod risk_return;
pub mod time_value;
pub mod valuation;
