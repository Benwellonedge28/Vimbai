//! A control account's link to the ledger it controls, by the role it carries, never by a shared number prefix: 1100 does not own
//! 1101 because they begin alike.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlLink {
    pub control: String,
    /// What it controls, as its role says: receivables, payables, inventory.
    pub controls: String,
}

pub fn link(account: &Value) -> Option<ControlLink> {
    let role = account
        .get("role")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    let controls = match role {
        "receivable" => "customers",
        "payable" => "suppliers",
        "inventory" => "stock",
        "tax_payable" => "tax returns",
        "net_pay_payable" | "statutory_payable" => "payroll",
        _ => return None,
    };
    Some(ControlLink {
        control: account
            .get("account_number")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        controls: controls.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_shared_prefix_links_nothing_and_a_role_does() {
        assert!(link(&json!({"account_number": "1101", "name": "Receivables 2"})).is_none());
        let control = link(&json!({"account_number": "1100", "role": "receivable"})).unwrap();
        assert_eq!(control.controls, "customers");
    }
}
