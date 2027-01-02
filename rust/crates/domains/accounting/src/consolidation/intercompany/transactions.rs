//! Intercompany transactions: both sides' durable effects are kept as they are, and any group-only adjustment is
//! identified separately.

pub struct Pair {
    pub original: String,
    pub counterpart: String,
    pub group_adjustment: Option<String>,
}

pub fn pair(original: &str, counterpart: &str, adjustment: Option<&str>) -> Pair {
    Pair {
        original: original.into(),
        counterpart: counterpart.into(),
        group_adjustment: adjustment.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_adjustment_is_separate_from_both_sides() {
        let paired = pair("je-a-1", "je-b-7", Some("grp-adj-1"));
        assert_eq!(
            (paired.original.as_str(), paired.counterpart.as_str()),
            ("je-a-1", "je-b-7")
        );
        assert!(paired.group_adjustment.is_some());
    }
}
