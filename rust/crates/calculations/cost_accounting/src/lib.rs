#![forbid(unsafe_code)]
//! Cost accounting: what things cost to make, what they should have cost, and what to make with what there is.
//!
//! Every calculator is a function from JSON to JSON. Amounts are exact and leave as text, a figure that cannot be worked out
//! is null, and one that is needed and was not sent is refused by name. These are sums: nothing is recorded or posted.

pub mod activity_based;
pub mod actual_cost;
pub mod budgeted_cost;
pub mod cost_accounting_core;
pub mod cost_centre;
pub mod cost_of_capital;
pub mod equivalent_units;
pub mod job_costing;
pub mod lifecycle;
pub mod limiting_factor;
pub mod make_or_buy;
pub mod margin_safety;
pub mod marginal;
pub mod material_variance;
pub mod order_acceptance;
pub mod overhead_apportionment;
pub mod overhead_variance;
pub mod prime_cost;
pub mod standard_cost;
pub mod target_cost;
pub mod throughput;
pub mod total_production_cost;
