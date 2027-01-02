//! The policy for a past event: the edition in effect on the event's day, among the editions known at the time being looked back from. An
//! edition recorded later does not apply backwards.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyEditionAt {
    pub edition: u32,
    pub effective_from: CivilDate,
    pub recorded_position: u64,
}

pub fn policy_for(
    editions: &[PolicyEditionAt],
    event_day: CivilDate,
    known_at: u64,
) -> Option<&PolicyEditionAt> {
    editions
        .iter()
        .filter(|one| one.effective_from <= event_day && one.recorded_position <= known_at)
        .max_by_key(|one| (one.effective_from, one.recorded_position))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edition_recorded_later_does_not_reach_back() {
        let day = |m| CivilDate::new(2027, m, 1).unwrap();
        let editions = [
            PolicyEditionAt {
                edition: 1,
                effective_from: day(1),
                recorded_position: 1,
            },
            PolicyEditionAt {
                edition: 2,
                effective_from: day(1),
                recorded_position: 50,
            },
        ];
        assert_eq!(policy_for(&editions, day(3), 10).unwrap().edition, 1);
        assert_eq!(policy_for(&editions, day(3), 60).unwrap().edition, 2);
    }
}
