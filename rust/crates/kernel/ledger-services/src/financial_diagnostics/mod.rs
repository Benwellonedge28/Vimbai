//! Looking for trouble in a Book's records (balances that do not add up, duplicated movements, corrections that loop, references to
//! nothing, gaps, stale figures) and explaining each finding from the evidence. A diagnostic changes nothing and approves nothing.

pub mod affected_scope;
pub mod classification;
pub mod detection;
pub mod diagnostic_request;
pub mod diagnostic_result;
pub mod evidence;
pub mod explanation;
pub mod finding;
pub mod verification;

pub use detection::diagnose;
pub use finding::Finding;
