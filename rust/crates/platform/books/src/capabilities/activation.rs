//! Turning a capability on for a Book. It shows as on only once its owner answered that it is on.

use crate::contracts::Outcome;

/// What the Book shows about a capability being turned on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    On,
    /// Asked for, with no qualified answer yet.
    Pending,
    /// The owner refused, or could not tell.
    NotOn(String),
}

pub fn shown(owner_answer: &Outcome<()>) -> Shown {
    match owner_answer {
        Outcome::Qualified(()) => Shown::On,
        Outcome::Unqualified(_) => Shown::Pending,
        Outcome::Unresolved(why) | Outcome::Unavailable(why) => Shown::NotOn(why.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owners_yes_shows_it_on() {
        assert_eq!(shown(&Outcome::Qualified(())), Shown::On);
        assert_eq!(
            shown(&Outcome::Unqualified("queued".into())),
            Shown::Pending
        );
        assert!(matches!(
            shown(&Outcome::Unavailable("down".into())),
            Shown::NotOn(_)
        ));
    }
}
