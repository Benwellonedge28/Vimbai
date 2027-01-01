//! The double-entry helper as it shipped. A valid answer from it checks arithmetic; it posts nothing.

pub use crate::double_entry::{
    account_types, analyze_transaction, calculate_entry, validate_entry,
};
