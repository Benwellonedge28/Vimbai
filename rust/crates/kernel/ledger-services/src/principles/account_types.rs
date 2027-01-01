//! The account types the reference knows, each with its stable token, the kind it belongs to and the side it grows on. A type it does
//! not know is answered as unsupported, never as the nearest one.

use crate::double_entry::{category, normal_balance, ACCOUNT_TYPES, FINANCIAL_EXPENSE};

/// The kinds a Book's chart uses directly.
pub const KINDS: [&str; 5] = ["asset", "liability", "equity", "revenue", "expense"];

/// The edition of this catalogue of types.
pub const EDITION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountType {
    pub token: &'static str,
    pub kind: &'static str,
    pub side: &'static str,
}

pub fn all() -> Vec<AccountType> {
    ACCOUNT_TYPES
        .iter()
        .copied()
        .chain([FINANCIAL_EXPENSE])
        .map(|token| AccountType {
            token,
            kind: category(token),
            side: normal_balance(token),
        })
        .collect()
}

/// The kind of a type the reference knows, or of one of the five kinds themselves; none for anything else.
pub fn category_of(token: &str) -> Option<&'static str> {
    if let Some(kind) = KINDS.iter().find(|kind| **kind == token) {
        return Some(kind);
    }
    all()
        .into_iter()
        .find(|one| one.token == token)
        .map(|one| one.kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_has_a_kind_and_a_side_and_an_unknown_one_has_neither() {
        assert_eq!(all().len(), 16);
        assert_eq!(category_of("fixed_asset"), Some("asset"));
        assert_eq!(category_of("revenue"), Some("revenue"));
        assert_eq!(category_of("Revenue"), None, "tokens are exact");
    }
}
