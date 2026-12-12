//! Bind a Book report operation and its selected account to the Book admitted by tenancy.

use serde_json::Value;
use vimbai_store::StoreError;

use crate::{
    context::{builder::SecurityContext, resource::Resource},
    enforcement::resource_binding,
};

pub(crate) fn report_resource(
    context: &SecurityContext,
    report: &str,
    parameters: &Value,
) -> Result<Resource, StoreError> {
    resource_binding::report_target(context, report, parameters)
}
