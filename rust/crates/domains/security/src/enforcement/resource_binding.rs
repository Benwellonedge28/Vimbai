//! Bind report permissions to the actual Book-scoped account or report target.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::context::{builder::SecurityContext, resource::Resource};

pub(crate) fn report_target(
    context: &SecurityContext,
    operation: &str,
    parameters: &Value,
) -> Result<Resource, StoreError> {
    let account = parameters.get("account_number");
    let bank = parameters.get("bank_account");
    if account.is_some() && bank.is_some() {
        return Err(refused("protected report has more than one target account"));
    }
    let target = account
        .or(bank)
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| refused("invalid protected report target"))
        })
        .transpose()?
        .unwrap_or(operation);
    Resource::new(context.scope().book_id.clone(), target.to_owned())
        .map_err(|error| refused(error.code()))
}
