//! The rules for a type, as the reference states them, with the edition of the catalogue they came from. A rule is a description of
//! how the type behaves; it posts nothing.

use serde_json::Value;

use crate::principles::account_types::EDITION;

#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    pub token: String,
    pub edition: u32,
    pub body: Value,
}

pub fn rules(token: &str) -> Option<Rules> {
    crate::double_entry::account_rules(token)
        .ok()
        .map(|body| Rules {
            token: token.to_owned(),
            edition: EDITION,
            body,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_name_their_edition_and_an_unknown_type_has_none() {
        let revenue = rules("revenue").expect("rules");
        assert_eq!(revenue.edition, EDITION);
        assert_eq!(revenue.body["normal_balance"], "credit");
        assert!(rules("mystery").is_none());
    }
}
