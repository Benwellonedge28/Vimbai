//! Checking a rendered draft: it has two sides, and, when its amount is given, the kernel says they balance. A draft that passes is a
//! draft that may be offered; it is not approved or posted.

use vimbai_common::Money;

use crate::principles::templates::rendering::Drafted;
use crate::principles::validation_service::validate;

pub fn check(draft: &Drafted) -> Vec<String> {
    let mut problems = Vec::new();
    if draft.lines.len() < 2 {
        problems.push("a draft needs two sides".to_owned());
    }
    if !draft.ready {
        problems.extend(
            draft
                .unresolved
                .iter()
                .map(|what| format!("{what} is not given yet")),
        );
        return problems;
    }
    let money = |value: &serde_json::Value| {
        value
            .as_str()
            .and_then(|text| Money::parse(text).ok())
            .unwrap_or_else(Money::zero)
    };
    let lines: Vec<(Money, Money)> = draft
        .lines
        .iter()
        .map(|line| (money(&line["debit"]), money(&line["credit"])))
        .collect();
    problems.extend(validate(&lines).problems);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::principles::templates::rendering::render;
    use serde_json::json;

    #[test]
    fn a_filled_draft_balances_and_an_unfilled_one_says_what_is_missing() {
        assert!(check(&render("purchase", &json!({"amount": "9.99"})).unwrap()).is_empty());
        assert_eq!(
            check(&render("purchase", &json!({})).unwrap()),
            vec!["amount is not given yet"]
        );
    }
}
