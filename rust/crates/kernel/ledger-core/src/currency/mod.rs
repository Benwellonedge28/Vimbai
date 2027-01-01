//! Which money an amount is in. Amounts in different currencies are never added or compared as equal.

pub mod amount_binding;
pub mod balance_constraints;
pub mod conversion_evidence;
pub mod denomination;
pub mod functional_currency;
pub mod rate_reference;
pub mod rate_version;
pub mod reference;
pub mod reporting_currency;
pub mod revaluation_constraints;
pub mod rounding_constraints;
pub mod settlement_constraints;
pub mod transaction_currency;
pub mod verification;
