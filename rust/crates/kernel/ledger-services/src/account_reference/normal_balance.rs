//! The side an account's balance normally sits on, from the account's own record or the rule for its type, never from the sign of
//! what it holds today. A type the rules do not know has no side.

use crate::account_reference::descriptor::AccountDescriptor;
use crate::principles::account_types::category_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
    Unknown,
}

pub fn side_of(account: &AccountDescriptor) -> Side {
    match account.normal_balance.as_str() {
        "debit" => Side::Debit,
        "credit" => Side::Credit,
        _ => match category_of(&account.account_type) {
            Some("asset" | "expense") => Side::Debit,
            Some(_) => Side::Credit,
            None => Side::Unknown,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_side_comes_from_the_record_or_the_type_and_an_unknown_type_has_none() {
        let contra =
            AccountDescriptor::of(&json!({"account_type": "asset", "normal_balance": "credit"}));
        assert_eq!(side_of(&contra), Side::Credit);
        assert_eq!(
            side_of(&AccountDescriptor::of(&json!({"account_type": "expense"}))),
            Side::Debit
        );
        assert_eq!(
            side_of(&AccountDescriptor::of(&json!({"account_type": "mystery"}))),
            Side::Unknown
        );
    }
}
