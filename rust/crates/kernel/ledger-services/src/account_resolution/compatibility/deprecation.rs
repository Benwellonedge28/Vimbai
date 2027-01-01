//! Whether a Book may stop using the name lookup: only when every account in its chart carries a role, so nothing it posts to is found
//! by name any more.

use serde_json::Value;

pub fn may_retire(chart: &[Value]) -> bool {
    chart.iter().all(|account| {
        !account
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .is_empty()
    })
}
