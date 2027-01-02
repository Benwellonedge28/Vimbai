//! An account's settings over time: each revision with the day it took effect. A later change does not rewrite an earlier one.

use crate::history::reader::Revision;

pub fn in_effect_on<'a>(revisions: &'a [Revision], day: &str) -> Option<&'a Revision> {
    revisions
        .iter()
        .filter(|revision| {
            revision
                .value
                .get("effective")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|from| from <= day)
        })
        .max_by_key(|revision| revision.position)
}
