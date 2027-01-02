//! An account by its number in one chart. A number the chart holds twice is refused rather than either being taken.

use serde_json::Value;

use crate::account_resolution::request::ChartSnapshot;
use crate::foundation::ServiceError;

pub fn by_number<'a>(
    chart: &'a ChartSnapshot,
    number: &str,
) -> Result<Option<&'a Value>, ServiceError> {
    let found: Vec<&Value> = chart
        .accounts
        .iter()
        .filter(|account| account.get("account_number").and_then(Value::as_str) == Some(number))
        .collect();
    match found.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(ServiceError::Refused(format!(
            "the chart holds account {number} more than once"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_number_held_twice_is_refused() {
        let chart = ChartSnapshot::complete(
            1,
            vec![
                json!({"account_number": "1"}),
                json!({"account_number": "1"}),
            ],
        );
        assert!(by_number(&chart, "1").is_err());
        assert!(by_number(&chart, "2").unwrap().is_none());
    }
}
