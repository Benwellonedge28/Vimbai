//! Payables: supplier liabilities, built from accepted bills, credits, allocations and settlement evidence in one Book. A
//! USD 30 settlement with no application record keeps the USD 100 payable and shows USD 30 unallocated.

pub mod ageing;
pub mod allocations;
pub mod debit_notes;
pub mod open_items;
pub mod recognition;
pub mod reconciliation;
pub mod settlements;
