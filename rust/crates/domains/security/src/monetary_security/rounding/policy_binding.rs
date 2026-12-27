//! Bind explicit half-even rounding to a Book, policy revision and canonical currency.

use vimbai_store::{read::refused, StoreError};

use crate::{
    foundation::validation::identifier,
    monetary_security::currency_binding::require_bound_currency,
    policies::versioning::epoch::validate_revision,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundingPolicy<'a> {
    pub(super) book_id: &'a str,
    pub(super) organisation_id: Option<&'a str>,
    pub(super) revision: &'a str,
    pub(super) currency: &'a str,
    pub(super) scale: i64,
}

impl<'a> RoundingPolicy<'a> {
    /// Construct a policy binding from trusted policy and scope inputs.
    pub fn for_currency_display(
        book_id: &'a str,
        organisation_id: Option<&'a str>,
        revision: &'a str,
        currency: &'a str,
    ) -> Result<Self, StoreError> {
        if identifier(book_id).is_err() || organisation_id.is_some_and(|id| identifier(id).is_err())
        {
            return Err(refused("security.money.invalid_rounding_scope"));
        }
        validate_revision(revision)?;
        let entry = require_bound_currency(currency, currency)?;
        let scale = entry
            .places()
            .ok()
            .filter(|places| *places <= vimbai_store::amounts::WIRE_AMOUNT_SCALE)
            .ok_or_else(|| refused("security.money.unsupported_rounding_scale"))?;
        Ok(Self {
            book_id,
            organisation_id,
            revision,
            currency,
            scale,
        })
    }
}
