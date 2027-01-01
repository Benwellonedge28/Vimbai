//! Read-only references to a Book's accounts: what identifies an account (its number, in its Book, at an edition of its record),
//! kept apart from what it is called, how it is classified, where it sits in the chart and whether it is in use. Nothing here is a
//! second chart; every reference is read from the Book's own.

pub mod classification;
pub mod control_reference;
pub mod descriptor;
pub mod effective_assignment;
pub mod hierarchy_reference;
pub mod historical_descriptor;
pub mod lookup;
pub mod normal_balance;
pub mod parent_reference;
pub mod reference_validation;
pub mod status;
pub mod subsidiary_reference;

pub use descriptor::AccountDescriptor;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_accounts_called_cash_are_two_references_with_their_editions() {
        let one = AccountDescriptor::of(
            &json!({"account_number": "1000", "name": "Cash", "updated_at": "e1"}),
        );
        let two = AccountDescriptor::of(
            &json!({"account_number": "1001", "name": "Cash", "updated_at": "e2"}),
        );
        assert_eq!(one.name, two.name);
        assert_ne!(one.number, two.number);
        assert_ne!(one.edition, two.edition);
    }
}
