//! Produce exact, budgeted monetary attributes for a protected operation.

use std::num::NonZeroUsize;

use vimbai_common::Money;
use vimbai_store::StoreError;

use super::{amount_constraints, precision::canonicalisation};

/// The authoritative total comes from accounting validation. The security
/// policy receives plain decimal text that the journal can store exactly.
pub fn journal_policy_total(
    total: &Money,
    digit_budget: NonZeroUsize,
) -> Result<String, StoreError> {
    amount_constraints::require_positive_total(total)?;
    canonicalisation::canonical_policy_amount(total, digit_budget)
}
