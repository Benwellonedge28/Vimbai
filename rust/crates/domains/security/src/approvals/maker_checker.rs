//! Apply the maker/checker rule to the actor admitted by the API.

use super::separation_of_duties::require_distinct;
use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

pub(super) fn require_reviewer<'a>(
    scope: &BookScope,
    proposal: &'a Value,
) -> Result<&'a str, StoreError> {
    let proposer = field(proposal, "proposed_by");
    require_distinct(proposer, &scope.user_id)?;
    Ok(proposer)
}
