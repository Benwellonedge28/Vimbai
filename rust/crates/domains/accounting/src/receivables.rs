//! Receivables: Accounting's measurement and reconciliation of what customers owe. It is not the customer master and it
//! does not collect payments. A USD 100 invoice with a verified USD 30 receipt still shows USD 100 due until the
//! allocation commits, and exactly USD 70 afterwards.

pub mod ageing;
pub mod allocations;
pub mod configuration;
pub mod credit_notes;
pub mod impairment;
pub mod open_items;
pub mod recognition;
pub mod reconciliation;
pub mod settlements;
