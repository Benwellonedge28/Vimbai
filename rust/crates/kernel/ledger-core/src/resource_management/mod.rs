//! How much work a check may do. The budget itself is Common's; this module only uses it, so there is no second kind of budget.

pub mod budget;
pub mod budget_context;
pub mod cancellation_contract;
pub mod canonicalisation_cost;
pub mod collection_cost;
pub mod consumption;
pub mod decimal_cost;
pub mod exhaustion;
pub mod input_cost;
pub mod proof_cost;
pub mod streaming_budget;
pub mod validation_cost;
pub mod verification;
