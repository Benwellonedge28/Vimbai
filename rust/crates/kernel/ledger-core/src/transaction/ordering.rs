//! Positions compare only within one stream. Position four in one Book and position four in another are two different places and
//! neither comes first.

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamPosition {
    pub stream: String,
    pub at: u64,
}

pub fn compare(a: &StreamPosition, b: &StreamPosition) -> Option<Ordering> {
    (a.stream == b.stream).then(|| a.at.cmp(&b.at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_number_in_two_streams_does_not_compare() {
        let at = |stream: &str, at| StreamPosition {
            stream: stream.into(),
            at,
        };
        assert_eq!(compare(&at("S1", 4), &at("S2", 4)), None);
        assert_eq!(compare(&at("S1", 3), &at("S1", 4)), Some(Ordering::Less));
    }
}
