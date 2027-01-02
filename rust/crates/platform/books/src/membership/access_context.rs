//! Whose rules apply to a Book: a Book someone keeps for themselves, or one an organisation owns. This is settled before
//! Access Control is asked, and an organisation's Book never falls back to the personal rules when the organisation
//! cannot be reached.

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Context {
    Independent { owner: String },
    Organisation { organisation: String },
}

/// The context from Tenancy's record. If the Book is an organisation's and the organisation's answer is missing, the
/// question is refused; it is not answered as if the Book were personal.
pub fn resolve(
    owner: &str,
    organisation: Option<&str>,
    organisation_reachable: bool,
) -> Result<Context, BookError> {
    match organisation {
        None => Ok(Context::Independent {
            owner: owner.to_owned(),
        }),
        Some(organisation) if organisation_reachable => Ok(Context::Organisation {
            organisation: organisation.to_owned(),
        }),
        Some(_) => Err(BookError::IncompleteEvidence(
            "This Book belongs to an organisation that cannot be reached now.".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_organisations_book_does_not_fall_back_to_personal_rules() {
        assert_eq!(
            resolve("u", None, false).unwrap(),
            Context::Independent { owner: "u".into() }
        );
        assert!(resolve("u", Some("coop"), false).is_err());
        assert!(matches!(
            resolve("u", Some("coop"), true).unwrap(),
            Context::Organisation { .. }
        ));
    }
}
