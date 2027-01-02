//! Whether a person may use a capability in a Book now. It takes four separate yeses: the owner supports it, policy
//! offers it to the Book's profile, the person's role is granted it by the access owner, and the plan includes it when
//! it is paid. The deployment must also run it in the mode asked for.

use super::availability::Availability;
use super::definition::Definition;
use crate::contracts::Outcome;
use crate::foundation::book_type::Classification;

/// How the capability would run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Online,
    Offline,
}

pub struct Question<'a> {
    pub definition: &'a Definition,
    pub classification: &'a Classification,
    /// The access owner's answer about this person's role.
    pub role_granted: &'a Outcome<bool>,
    /// The commercial owner's answer, asked only for paid capabilities.
    pub entitled: &'a Outcome<bool>,
    pub mode: Mode,
    pub modes_supported: &'a [Mode],
}

pub fn resolve(question: &Question<'_>) -> Availability {
    let name = &question.definition.id.name;
    let Some(profile) = question.classification.profile() else {
        return Availability::Unresolved(format!(
            "The Book's type is not known, so {name} is not offered."
        ));
    };
    if !question.definition.owner_supports || !question.definition.offered(profile) {
        return Availability::Unsupported(format!("{name} is not available for this Book."));
    }
    if !question.modes_supported.contains(&question.mode) {
        return Availability::Unsupported(format!("{name} does not run in this mode."));
    }
    match question.role_granted {
        Outcome::Qualified(true) => {}
        Outcome::Unavailable(why) => return Availability::ServiceUnavailable(why.clone()),
        _ => return Availability::Unauthorized(format!("Your role does not include {name}.")),
    }
    if question.definition.paid {
        match question.entitled {
            Outcome::Qualified(true) => {}
            Outcome::Unavailable(why) => return Availability::ServiceUnavailable(why.clone()),
            _ => return Availability::NotEntitled(format!("The plan does not include {name}.")),
        }
    }
    Availability::Available
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::definition::CapabilityId;
    use crate::foundation::book_type::BookTypeId;

    #[test]
    fn each_yes_is_needed_and_each_no_is_named() {
        let definition = Definition {
            id: CapabilityId::new("payroll", 1),
            owner_supports: true,
            offered_to: vec![BookTypeId::Company],
            depends_on: vec![],
            paid: true,
        };
        let company = Classification::Resolved {
            profile: BookTypeId::Company,
            edition: 1,
        };
        let yes = Outcome::Qualified(true);
        let ask = |classification, role: &Outcome<bool>, entitled: &Outcome<bool>, mode| {
            resolve(&Question {
                definition: &definition,
                classification,
                role_granted: role,
                entitled,
                mode,
                modes_supported: &[Mode::Online],
            })
        };
        assert!(ask(&company, &yes, &yes, Mode::Online).is_available());
        assert_eq!(
            ask(&company, &yes, &yes, Mode::Offline).code(),
            "unsupported"
        );
        assert_eq!(
            ask(&company, &Outcome::Qualified(false), &yes, Mode::Online).code(),
            "unauthorized"
        );
        assert_eq!(
            ask(&company, &yes, &Outcome::Qualified(false), Mode::Online).code(),
            "not_entitled"
        );
        assert_eq!(
            ask(
                &company,
                &yes,
                &Outcome::Unavailable("plans".into()),
                Mode::Online
            )
            .code(),
            "service_unavailable"
        );
        let household = Classification::Resolved {
            profile: BookTypeId::Household,
            edition: 1,
        };
        assert_eq!(
            ask(&household, &yes, &yes, Mode::Online).code(),
            "unsupported"
        );
        let legacy = Classification::Unresolved {
            legacy_tier: Some("business".into()),
        };
        assert_eq!(ask(&legacy, &yes, &yes, Mode::Online).code(), "unresolved");
    }
}
