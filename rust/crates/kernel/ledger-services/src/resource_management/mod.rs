//! Limits on how much work a read may do: steps, bytes, rows, evidence. A read that runs out stops where it safely can and says which
//! limit it reached and where to carry on. Running out is never a financial refusal.

pub mod budget;
pub mod cancellation;
pub mod computation_budget;
pub mod continuation;
pub mod evidence_budget;
pub mod exhaustion;
pub mod memory_budget;
pub mod pagination_budget;
pub mod progress;
pub mod query_budget;
pub mod result_budget;
pub mod streaming_budget;
pub mod verification_budget;

pub use exhaustion::Exhausted;
