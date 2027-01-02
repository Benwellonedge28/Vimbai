//! The changes in an incremental window: it keeps the bookmark it started from, includes removals, and tells "no
//! changes" apart from "could not tell".

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coverage {
    Changes {
        added: Vec<String>,
        removed: Vec<String>,
    },
    NoChanges,
    Unknown,
}

pub fn inventory(seen_whole_window: bool, added: Vec<String>, removed: Vec<String>) -> Coverage {
    match (seen_whole_window, added.is_empty() && removed.is_empty()) {
        (false, _) => Coverage::Unknown,
        (true, true) => Coverage::NoChanges,
        (true, false) => Coverage::Changes { added, removed },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_is_not_no_changes() {
        assert_eq!(inventory(false, vec![], vec![]), Coverage::Unknown);
        assert_eq!(inventory(true, vec![], vec![]), Coverage::NoChanges);
        assert!(matches!(
            inventory(true, vec![], vec!["r1".into()]),
            Coverage::Changes { .. }
        ));
    }
}
