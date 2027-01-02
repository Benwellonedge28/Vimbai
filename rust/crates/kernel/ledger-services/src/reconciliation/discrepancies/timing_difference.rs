//! A row on one side of a cut-off and its partner on the other: both days kept, and which cut-off placed it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingDifference {
    pub left_day: String,
    pub right_day: String,
    pub cut_off: String,
}

pub fn of(left_day: &str, right_day: &str, cut_off: &str) -> Option<TimingDifference> {
    let left_before = left_day < cut_off;
    let right_before = right_day < cut_off;
    (left_before != right_before).then(|| TimingDifference {
        left_day: left_day.to_owned(),
        right_day: right_day.to_owned(),
        cut_off: cut_off.to_owned(),
    })
}
