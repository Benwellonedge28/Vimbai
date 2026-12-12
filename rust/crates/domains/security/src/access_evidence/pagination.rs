//! Page sizing for the existing access history response.

use serde_json::Value;

/// The tail asked for: fifty when nothing was said, and never nothing at all.
pub(super) fn limit_of(payload: &Value) -> usize {
    let asked = vimbai_store::read::whole(payload, "limit") as usize;
    if asked == 0 {
        50
    } else {
        asked
    }
}

