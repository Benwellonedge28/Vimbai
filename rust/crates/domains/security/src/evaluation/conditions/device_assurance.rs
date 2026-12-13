//! Require verified device evidence when the policy calls for it.

use crate::context::builder::SecurityContext;

pub(in crate::evaluation) fn satisfies(required: bool, context: &SecurityContext) -> bool {
    !required || context.device().is_some()
}
