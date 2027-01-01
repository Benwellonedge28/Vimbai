//! The side a type normally grows on, by the rule for its type. An unknown type has no side; it is not given the debit side because
//! most types have it.

use crate::principles::account_types::category_of;

pub fn side(token: &str) -> Option<&'static str> {
    match category_of(token)? {
        "asset" | "expense" => Some("debit"),
        _ => Some("credit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_type_has_no_side() {
        assert_eq!(side("current_liability"), Some("credit"));
        assert_eq!(side("selling_expense"), Some("debit"));
        assert_eq!(side("unknown"), None);
    }
}
