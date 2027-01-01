//! The principles of double entry as a reference a person can read and a template a screen can fill: the account types and the side
//! each grows on, the rules for each, the accounting equation, worked examples, and suggestions for an entry described in words.
//! All of it is advice. Nothing here posts, approves or settles anything, and the arithmetic of a balanced entry is the ledger
//! kernel's, asked rather than repeated.

pub mod account_rules;
pub mod account_types;
pub mod accounting_equation;
pub mod catalogue;
pub mod compatibility;
pub mod normal_balance;
pub mod reference_examples;
pub mod suggestions;
pub mod templates;
pub mod validation_response;
pub mod validation_service;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_template_with_an_input_missing_is_a_draft_that_says_what_is_missing() {
        let drafted = templates::rendering::render("sale", &json!({})).expect("a template");
        assert!(!drafted.ready);
        assert_eq!(drafted.unresolved, vec!["amount"]);
        assert_eq!(drafted.edition, templates::version::EDITION);
    }
}
