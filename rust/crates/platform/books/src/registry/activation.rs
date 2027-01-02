//! Which profiles a deployment offers. Each is switched on by itself; a client that cannot show a profile properly is
//! told it is unavailable rather than shown it as something else.

use std::collections::BTreeSet;

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activation {
    active: BTreeSet<BookTypeId>,
}

impl Activation {
    /// A deployment's activation from the profile ids it switched on. Unknown ids are refused by name.
    pub fn from_ids(ids: &[&str]) -> Result<Self, BookError> {
        let active = ids
            .iter()
            .map(|id| BookTypeId::parse(id))
            .collect::<Result<_, _>>()?;
        Ok(Activation { active })
    }

    /// Every launch profile switched on.
    pub fn all() -> Self {
        Activation {
            active: BookTypeId::ALL.into_iter().collect(),
        }
    }

    /// Whether a client that can show `shown` may open a Book of `profile` here.
    pub fn offer(&self, profile: BookTypeId, shown: &[BookTypeId]) -> Result<(), BookError> {
        if !self.active.contains(&profile) {
            return Err(BookError::CapabilityUnavailable(format!(
                "{profile} Books are not offered on this deployment."
            )));
        }
        if !shown.contains(&profile) {
            return Err(BookError::CapabilityUnavailable(format!(
                "This app cannot show a {profile} Book yet; update it to open one."
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_profile_is_gated_alone_and_an_app_that_cannot_show_it_is_told_so() {
        let some =
            Activation::from_ids(&[BookTypeId::Personal.id(), BookTypeId::Company.id()]).unwrap();
        assert!(some.offer(BookTypeId::Personal, &BookTypeId::ALL).is_ok());
        assert!(some.offer(BookTypeId::Hustle, &BookTypeId::ALL).is_err());
        assert!(some
            .offer(BookTypeId::Company, &[BookTypeId::Personal])
            .is_err());
        assert!(Activation::from_ids(&["business"]).is_err());
    }
}
