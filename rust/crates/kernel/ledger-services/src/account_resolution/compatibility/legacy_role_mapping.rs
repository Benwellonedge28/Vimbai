//! Roles proposed for the roleless accounts of an older Book, by the name lookup, for a person to confirm. A proposal changes nothing
//! until it is confirmed, and an account two roles could fit is proposed for neither.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub account: String,
    pub role: String,
}

pub fn propose(chart: &[Value], roles: &[&str]) -> Vec<Proposal> {
    let text = |account: &Value, key: &str| {
        account
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_lowercase()
    };
    let mut proposals = Vec::new();
    for account in chart
        .iter()
        .filter(|account| text(account, "role").is_empty())
    {
        let name = text(account, "name");
        let fits: Vec<&&str> = roles
            .iter()
            .filter(|role| name.contains(&role.replace('_', " ")))
            .collect();
        if let [role] = fits.as_slice() {
            proposals.push(Proposal {
                account: text(account, "account_number"),
                role: (**role).to_owned(),
            });
        }
    }
    proposals
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn one_fit_is_proposed_and_two_are_left_for_a_person() {
        let chart = [
            json!({"account_number": "4000", "name": "Sales"}),
            json!({"account_number": "4050", "name": "Sales returns"}),
            json!({"account_number": "1100", "name": "Receivable", "role": "receivable"}),
        ];
        let found = propose(&chart, &["sales", "sales_returns"]);
        assert_eq!(
            found,
            vec![Proposal {
                account: "4000".into(),
                role: "sales".into()
            }]
        );
    }
}
