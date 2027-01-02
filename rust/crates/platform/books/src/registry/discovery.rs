//! What an app is shown when it asks which Book types it may open: only the profiles switched on here, and an older Book
//! whose tier is ambiguous shown as it is, with its candidates, never resolved on the way.

use serde_json::{json, Value};

use super::activation::Activation;
use crate::foundation::book_type::BookTypeId;
use crate::types::{compatibility, definition, descriptor};

/// The profiles a new Book may be opened as here, named in the caller's language.
pub fn offered(activation: &Activation, language: &str) -> Value {
    let rows: Vec<Value> = BookTypeId::ALL
        .into_iter()
        .filter(|profile| activation.offer(*profile, &BookTypeId::ALL).is_ok())
        .map(|profile| {
            let definition = definition::of(profile);
            json!({
                "book_type": profile.id(),
                "edition": definition.edition,
                "name": descriptor::name(profile, language),
                "trading": definition.trading,
                "shared": definition.shared,
            })
        })
        .collect();
    Value::Array(rows)
}

/// How an older Book's tier is shown: the tier as written and the profiles it could become, unresolved.
pub fn legacy(tier: &str) -> Value {
    match compatibility::candidates(tier) {
        Ok(candidates) => json!({
            "legacy_tier": tier,
            "resolved": false,
            "could_be": candidates.iter().map(|one| one.id()).collect::<Vec<_>>(),
        }),
        Err(_) => json!({"legacy_tier": tier, "resolved": false, "could_be": []}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_switched_on_profiles_are_offered_and_an_ambiguous_tier_stays_ambiguous() {
        let two =
            Activation::from_ids(&[BookTypeId::Personal.id(), BookTypeId::Hustle.id()]).unwrap();
        assert_eq!(offered(&two, "pt").as_array().unwrap().len(), 2);
        let business = legacy("business");
        assert_eq!(business["resolved"], json!(false));
        assert_eq!(business["could_be"].as_array().unwrap().len(), 3);
    }
}
