//! Editions of one dimension schema. Editions are compared only within the same schema; an edition of another schema is not earlier or
//! later, just unrelated. Earlier editions are kept so older lines are read by the rules they were written under.

use std::cmp::Ordering;

use crate::dimensions::schema_reference::SchemaRef;

pub fn compare_editions(first: &SchemaRef, second: &SchemaRef) -> Option<Ordering> {
    (first.name == second.name).then(|| first.edition.cmp(&second.edition))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editions_of_one_schema_are_ordered_and_of_two_schemas_are_not() {
        let at = |name: &str, edition| SchemaRef {
            name: name.into(),
            edition,
        };
        assert_eq!(
            compare_editions(&at("company", 1), &at("company", 2)),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_editions(&at("company", 1), &at("projects", 2)),
            None
        );
    }
}
