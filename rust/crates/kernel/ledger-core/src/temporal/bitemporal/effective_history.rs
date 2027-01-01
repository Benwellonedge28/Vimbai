//! Two questions, answered apart: on which day a fact took effect, and when the ledger came to know it. A view names both cuts.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact<T> {
    pub effective: CivilDate,
    pub recorded: u64,
    pub value: T,
}

/// The facts in effect by `day`, as known at `known_at`.
pub fn view<T>(facts: &[Fact<T>], day: CivilDate, known_at: u64) -> Vec<&Fact<T>> {
    facts
        .iter()
        .filter(|one| one.effective <= day && one.recorded <= known_at)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fact_backdated_later_is_in_effect_but_was_not_known_earlier() {
        let jan = CivilDate::new(2027, 1, 10).unwrap();
        let facts = [Fact {
            effective: jan,
            recorded: 30,
            value: "late bill",
        }];
        let end_of_jan = CivilDate::new(2027, 1, 31).unwrap();
        assert!(view(&facts, end_of_jan, 20).is_empty());
        assert_eq!(view(&facts, end_of_jan, 30).len(), 1);
    }
}
