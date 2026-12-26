//! A total that grows as new entries come in.

use std::collections::BTreeMap;

use super::Measure;
use crate::errors::{CommonError, ValidationError};
use crate::primitives::identifiers::Identifier;
use crate::primitives::sequences::SequencePlace;
use crate::validation::WorkBudget;

/// A total together with exactly which entries are in it: from each sequence one unbroken run.
///
/// Work that was interrupted can go on from [`RunningTotal::next`]. An entry that is in already is refused, not added again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningTotal<U> {
    pub(super) total: Measure<U>,
    pub(super) runs: BTreeMap<Identifier, Run>,
}

/// The first place that is in, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Run {
    pub first: u64,
    pub count: u64,
}

impl Run {
    /// The place after the last, if there is one.
    pub fn next(self) -> Option<u64> {
        self.first.checked_add(self.count)
    }
}

impl<U: Clone + PartialEq> RunningTotal<U> {
    /// Nothing yet. The first entry taken from a sequence is where its run begins.
    pub fn new(unit: U) -> Self {
        RunningTotal {
            total: Measure::zero(unit),
            runs: BTreeMap::new(),
        }
    }

    /// Take in the entry at `place`. A gap or a repeat is an error, and then nothing has changed.
    pub fn add(
        &mut self,
        place: &SequencePlace,
        value: &Measure<U>,
        budget: &mut WorkBudget,
    ) -> Result<(), CommonError> {
        let run = match self.runs.get(&place.sequence) {
            None => Run {
                first: place.ordinal,
                count: 1,
            },
            Some(run) if run.next() == Some(place.ordinal) => Run {
                first: run.first,
                count: run.count + 1,
            },
            Some(_) => return Err(ValidationError::Conflict.into()),
        };
        self.total = self.total.plus(value, budget)?;
        self.runs.insert(place.sequence.clone(), run);
        Ok(())
    }

    pub fn total(&self) -> &Measure<U> {
        &self.total
    }

    /// The place to go on from. `None` when nothing of this sequence is in, or it has no further places.
    pub fn next(&self, sequence: &Identifier) -> Option<SequencePlace> {
        let next = self.runs.get(sequence)?.next()?;
        Some(SequencePlace::new(sequence.clone(), next))
    }

    /// How many entries are in.
    pub fn count(&self) -> u128 {
        self.runs.values().map(|run| u128::from(run.count)).sum()
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::sum::tests::{budget, usd};
    use super::*;
    use crate::foundation::Name;
    use crate::primitives::identifiers::Namespace;

    pub fn place(till: &str, ordinal: u64) -> SequencePlace {
        let kind = Namespace::everywhere(Name::new("till").expect("a name"));
        SequencePlace::new(Identifier::new(kind, till).expect("an id"), ordinal)
    }

    pub fn total(till: &str, first: u64, values: &[&str]) -> RunningTotal<&'static str> {
        let mut total = RunningTotal::new("USD");
        for (at, value) in values.iter().enumerate() {
            total
                .add(&place(till, first + at as u64), &usd(value), &mut budget())
                .expect("in order");
        }
        total
    }

    #[test]
    fn going_on_after_an_interruption_adds_nothing_twice() {
        let mut running = total("a", 1, &["12", "-5"]);
        let before = running.clone();
        for wrong in [1, 2, 4] {
            assert_eq!(
                running.add(&place("a", wrong), &usd("-5"), &mut budget()),
                Err(ValidationError::Conflict.into())
            );
        }
        assert_eq!(running, before);
        let next = running.next(&place("a", 0).sequence).expect("a place");
        assert_eq!(next, place("a", 3));
        running.add(&next, &usd("3"), &mut budget()).expect("next");
        assert_eq!(running.total(), &usd("10"));
        assert_eq!(running.count(), 3);
    }

    #[test]
    fn an_entry_in_another_unit_is_refused_and_can_still_be_corrected() {
        let mut running = total("a", 1, &["12"]);
        let euro = Measure::new(usd("1").value, "EUR");
        assert!(running.add(&place("a", 2), &euro, &mut budget()).is_err());
        assert_eq!(running, total("a", 1, &["12"]));
        assert!(running
            .add(&place("a", 2), &usd("1"), &mut budget())
            .is_ok());
    }

    #[test]
    fn a_sequence_at_its_very_end_has_no_next_place() {
        let running = total("a", u64::MAX, &["1"]);
        assert_eq!(running.next(&place("a", 0).sequence), None);
        assert_eq!(running.next(&place("b", 0).sequence), None);
    }
}
