//! Counts reported about Books describe only the scope and interval they were taken over. A report that did not see
//! everything says how many it saw and that it is incomplete, rather than passing a partial count as the whole.

use serde_json::{json, Value};

pub fn aggregate(
    scope: &str,
    from: &str,
    to: &str,
    counts: &[(&str, u64)],
    descriptors_expected: u64,
) -> Value {
    let seen: u64 = counts.iter().map(|(_, count)| count).sum();
    json!({
        "scope": scope,
        "interval": {"from": from, "to": to},
        "counts": counts.iter().map(|(state, count)| json!({"state": state, "count": count})).collect::<Vec<_>>(),
        "observed": seen,
        "complete": seen == descriptors_expected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_count_says_it_is_partial() {
        let report = aggregate(
            "org-1",
            "2027-01-01",
            "2027-01-02",
            &[("active", 3), ("closed", 1)],
            6,
        );
        assert_eq!(report["observed"], json!(4));
        assert_eq!(report["complete"], json!(false));
    }
}
