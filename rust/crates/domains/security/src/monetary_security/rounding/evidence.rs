//! Reproducible evidence of one explicit Money rounding operation.

use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use vimbai_common::Money;
use vimbai_store::{read::refused, StoreError};

use super::policy_binding::RoundingPolicy;
use crate::{
    monetary_security::currency_binding::require_bound_currency, resource_security::decimal_cost,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoundingEvidence {
    pub(super) book_id: String,
    pub(super) organisation_id: Option<String>,
    pub(super) policy_revision: String,
    pub(super) currency: String,
    pub(super) method: String,
    pub(super) scale: i64,
    pub(super) input: String,
    pub(super) result: String,
    pub(super) adjustment: String,
}

impl RoundingEvidence {
    pub fn result(&self) -> &str {
        &self.result
    }
    pub fn adjustment(&self) -> &str {
        &self.adjustment
    }
}

/// Record the original literal, fixed result, and signed numerical adjustment.
pub fn capture(
    policy: &RoundingPolicy<'_>,
    presented_currency: &str,
    input: &str,
    digit_budget: NonZeroUsize,
) -> Result<RoundingEvidence, StoreError> {
    require_bound_currency(policy.currency, presented_currency)?;
    let exact_scale = decimal_cost::require_operand(input, digit_budget)?;
    let exact_scale =
        i64::try_from(exact_scale).map_err(|_| refused("security.money.invalid_rounding_scale"))?;
    let amount =
        Money::parse(input).map_err(|_| refused("security.money.invalid_rounding_operand"))?;
    let rounded = amount.round(policy.scale);
    Ok(RoundingEvidence {
        book_id: policy.book_id.into(),
        organisation_id: policy.organisation_id.map(str::to_owned),
        policy_revision: policy.revision.into(),
        currency: policy.currency.into(),
        method: "half_even".into(),
        scale: policy.scale,
        input: input.into(),
        result: rounded.to_fixed(policy.scale),
        adjustment: rounded
            .minus(&amount)
            .to_fixed(exact_scale.max(policy.scale)),
    })
}
