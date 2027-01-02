//! The starting settings a Book type suggests (its currency list, week start, terms wording). They shape what a screen
//! offers first; they never grant a capability or a role.

use serde_json::{json, Value};

use crate::foundation::book_type::BookTypeId;

/// The presentation defaults for a profile. Every key is a display choice the person can change.
pub fn for_profile(profile: BookTypeId) -> Value {
    let invoicing = matches!(
        profile,
        BookTypeId::Hustle | BookTypeId::SoleTrader | BookTypeId::Company
    );
    json!({
        "week_starts_on": "monday",
        "show_invoice_shortcuts": invoicing,
        "show_shared_budget": matches!(profile, BookTypeId::Household | BookTypeId::Community),
    })
}

/// Whether a default is a grant. None is.
pub fn is_grant(_key: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_display_choices_for_every_profile() {
        for profile in BookTypeId::ALL {
            let defaults = for_profile(profile);
            assert!(defaults
                .as_object()
                .unwrap()
                .keys()
                .all(|key| !is_grant(key)));
        }
        assert_eq!(
            for_profile(BookTypeId::Company)["show_invoice_shortcuts"],
            json!(true)
        );
    }
}
