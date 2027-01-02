//! Whether an account is in use: active, inactive, closed on a day, or not known. A closed account can still be read for the years
//! it was used; it only takes no new postings.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountStatus {
    Active,
    Inactive,
    Closed { on: String },
    Unknown,
}

impl AccountStatus {
    pub fn of(account: &Value) -> Self {
        let closed = account
            .get("closed_on")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        if !closed.is_empty() {
            return Self::Closed {
                on: closed.to_owned(),
            };
        }
        match account.get("is_active").or_else(|| account.get("active")) {
            Some(Value::Bool(true)) => Self::Active,
            Some(Value::Bool(false)) => Self::Inactive,
            // an account record that says nothing of it has always been in use, as the chart has always kept them
            None if account.get("account_number").is_some() => Self::Active,
            _ => Self::Unknown,
        }
    }

    pub fn takes_postings(&self) -> bool {
        matches!(self, Self::Active)
    }

    /// A closed or inactive account is still read; only one of unknown status is not vouched for.
    pub fn readable(&self) -> bool {
        !matches!(self, Self::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_closed_account_takes_no_postings_and_is_still_read() {
        let closed =
            AccountStatus::of(&json!({"account_number": "6100", "closed_on": "2026-06-30"}));
        assert!(!closed.takes_postings() && closed.readable());
        assert_eq!(
            AccountStatus::of(&json!({"account_number": "1", "is_active": false})),
            AccountStatus::Inactive
        );
        assert_eq!(AccountStatus::of(&json!({})), AccountStatus::Unknown);
    }
}
