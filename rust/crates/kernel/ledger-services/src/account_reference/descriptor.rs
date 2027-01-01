//! An account as a reference gives it: its number, which identifies it in its Book, the edition of its record, and its name, type,
//! side, parent and status as they stood in that edition. The name is for people; it identifies nothing.

use serde_json::Value;

use crate::account_reference::status::AccountStatus;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountDescriptor {
    pub number: String,
    pub edition: String,
    pub name: String,
    pub account_type: String,
    pub normal_balance: String,
    pub parent: Option<String>,
    pub role: Option<String>,
    pub status: AccountStatus,
    pub provisional: bool,
}

fn text(account: &Value, key: &str) -> String {
    account
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

impl AccountDescriptor {
    pub fn of(account: &Value) -> Self {
        let named = text(account, "account_name");
        let optional = |key: &str| Some(text(account, key)).filter(|one| !one.is_empty());
        Self {
            number: text(account, "account_number"),
            edition: text(account, "updated_at"),
            name: if named.is_empty() {
                text(account, "name")
            } else {
                named
            },
            account_type: text(account, "account_type"),
            normal_balance: text(account, "normal_balance"),
            parent: optional("parent_account_number"),
            role: optional("role"),
            status: AccountStatus::of(account),
            provisional: account.get("provisional") == Some(&Value::Bool(true)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_descriptor_keeps_the_number_and_edition_apart_from_the_name() {
        let cash = AccountDescriptor::of(&json!({
            "account_number": "1000", "name": "Cash", "account_type": "asset", "updated_at": "e3",
            "parent_account_number": "", "provisional": true
        }));
        assert_eq!(cash.number, "1000");
        assert_eq!(cash.edition, "e3");
        assert_eq!(cash.parent, None);
        assert!(cash.provisional);
    }
}
