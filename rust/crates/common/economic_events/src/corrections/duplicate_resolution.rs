//! Whether an event arriving is new, a repeat of one held, or a conflict with one held.

use crate::foundation::EconomicEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    New,
    /// The same identity and the same content: nothing is added, so replaying it never counts it twice.
    Repeat,
    /// The same identity and different content. Both are kept and reported; the order they arrived in does not choose one.
    Conflict,
}

pub fn admit(held: &[EconomicEvent], arriving: &EconomicEvent) -> Admission {
    let same = held.iter().filter(|one| one.id == arriving.id);
    let mut found = Admission::New;
    for one in same {
        if one == arriving {
            found = Admission::Repeat;
        } else {
            return Admission::Conflict;
        }
    }
    found
}
