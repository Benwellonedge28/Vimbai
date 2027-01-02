//! Figures kept apart from the journal so they read fast (balances, movements, dimensions), each in a generation made from a known
//! stretch of the journal. A projection never becomes the truth: it is checked against the journal, and a stale one says so.

pub mod account_projection;
pub mod balance_projection;
pub mod completeness;
pub mod consistency;
pub mod descriptor;
pub mod dimension_projection;
pub mod discrepancy;
pub mod freshness;
pub mod invalidation_contract;
pub mod lag;
pub mod movement_projection;
pub mod projection_reference;
pub mod reader;
pub mod rebuild_contract;
pub mod source_boundary;
pub mod verification;
pub mod version;
pub mod watermark;

pub use projection_reference::ProjectionRef;
pub use watermark::watermark;
