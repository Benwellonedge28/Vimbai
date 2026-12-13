//! Use the same exact derived-amount representation for posting and reversal.

use std::num::NonZeroUsize;

use vimbai_common::Money;
use vimbai_store::{amounts::WIRE_AMOUNT_SCALE, StoreError};

use super::{precision_loss, scale_validation};

pub(crate) fn canonical_policy_amount(
    amount: &Money,
    digit_budget: NonZeroUsize,
) -> Result<String, StoreError> {
    precision_loss::require_exact_wire_value(amount)?;
    let decimal = amount.to_fixed(WIRE_AMOUNT_SCALE);
    let canonical = if decimal.contains('.') {
        decimal.trim_end_matches('0').trim_end_matches('.')
    } else {
        decimal.as_str()
    };
    scale_validation::require_wire_operand(canonical, digit_budget)?;
    Ok(canonical.to_owned())
}
