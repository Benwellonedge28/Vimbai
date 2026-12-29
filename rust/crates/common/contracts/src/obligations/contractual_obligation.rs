//! An obligation, the conditions it waits on, and whether it is owed on a day.

use vimbai_common::temporal::CivilDate;

use crate::conditions::{all_of, Condition, ConditionStatus};
use crate::parties::PartyRole;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    pub obligor: PartyRole,
    pub what: String,
    pub due: CivilDate,
    pub conditions: Vec<Condition>,
    /// A dispute about this obligation alone. It holds this obligation back and no other.
    pub disputed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationState {
    NotYetDue,
    Owed,
    /// Its conditions are not shown either way.
    WaitingOnConditions,
    /// A condition was shown not met, with the evidence.
    Released(String),
    Disputed,
}

/// Whether the obligation is owed on a day. A condition not shown is not met, and a dispute about one obligation does not touch others.
pub fn owed(obligation: &Obligation, day: CivilDate) -> ObligationState {
    if obligation.disputed {
        return ObligationState::Disputed;
    }
    match all_of(&obligation.conditions) {
        ConditionStatus::NotMet { evidence } => ObligationState::Released(evidence),
        ConditionStatus::Unresolved => ObligationState::WaitingOnConditions,
        ConditionStatus::Met { .. } if day < obligation.due => ObligationState::NotYetDue,
        ConditionStatus::Met { .. } => ObligationState::Owed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn a_disputed_obligation_holds_back_only_itself() {
        let pay = |disputed| Obligation {
            obligor: PartyRole::Buyer,
            what: "pay an instalment".to_owned(),
            due: day("2027-02-28"),
            conditions: Vec::new(),
            disputed,
        };
        assert_eq!(
            owed(&pay(true), day("2027-03-01")),
            ObligationState::Disputed
        );
        assert_eq!(owed(&pay(false), day("2027-03-01")), ObligationState::Owed);
        assert_eq!(
            owed(&pay(false), day("2027-02-27")),
            ObligationState::NotYetDue
        );
        let waiting = Obligation {
            conditions: vec![Condition {
                description: "goods accepted".to_owned(),
                status: ConditionStatus::Unresolved,
            }],
            ..pay(false)
        };
        assert_eq!(
            owed(&waiting, day("2027-03-01")),
            ObligationState::WaitingOnConditions
        );
    }
}
