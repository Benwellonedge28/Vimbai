//! The kinds of difference a reconciliation finds, each with what shows it. None proposes a correction.

pub mod amount_mismatch;
pub mod classification_mismatch;
pub mod currency_mismatch;
pub mod duplicate_record;
pub mod missing_record;
pub mod scope_mismatch;
pub mod timing_difference;
