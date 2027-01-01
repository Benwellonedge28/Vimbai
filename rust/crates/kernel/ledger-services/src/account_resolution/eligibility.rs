//! Whether an account may take a posting: it is of the kind asked, it is open on the day, and it is not a heading that only groups
//! others. An account the caller named is held to the same test as one the chart found.

use serde_json::Value;
use vimbai_common::dates::{on_or_after, on_or_before};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ineligible {
    WrongKind { is: String, wanted: String },
    NotYetOpen { opens: String },
    Closed { closed: String },
    Inactive,
    Heading,
}

fn text(account: &Value, key: &str) -> String {
    account
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

pub fn check(account: &Value, kind: &str, day: Option<&str>) -> Result<(), Ineligible> {
    let is = text(account, "account_type");
    if !kind.is_empty() && is != kind {
        return Err(Ineligible::WrongKind {
            is,
            wanted: kind.to_owned(),
        });
    }
    if account.get("is_active") == Some(&Value::Bool(false))
        || account.get("active") == Some(&Value::Bool(false))
    {
        return Err(Ineligible::Inactive);
    }
    if account.get("is_header") == Some(&Value::Bool(true))
        || account.get("postable") == Some(&Value::Bool(false))
    {
        return Err(Ineligible::Heading);
    }
    if let Some(day) = day {
        let opens = text(account, "opened_on");
        if !opens.is_empty() && !on_or_after(day, &opens) {
            return Err(Ineligible::NotYetOpen { opens });
        }
        let closed = text(account, "closed_on");
        if !closed.is_empty() && !on_or_before(day, &closed) {
            return Err(Ineligible::Closed { closed });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_account_of_the_wrong_kind_a_closed_one_and_a_heading_are_each_named() {
        let rent =
            json!({"account_number": "6100", "account_type": "expense", "closed_on": "2026-06-30"});
        assert!(matches!(
            check(&rent, "revenue", None),
            Err(Ineligible::WrongKind { .. })
        ));
        assert!(check(&rent, "expense", Some("2026-06-30")).is_ok());
        assert!(matches!(
            check(&rent, "expense", Some("2026-07-01")),
            Err(Ineligible::Closed { .. })
        ));
        assert_eq!(
            check(
                &json!({"account_type": "asset", "is_header": true}),
                "asset",
                None
            ),
            Err(Ineligible::Heading)
        );
    }
}
