//! Entries sent as one group are posted all together or not at all. If any member fails, none is posted, and the report names every
//! member with its outcome.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub enum BatchOutcome<'a> {
    AllPass(Vec<&'a Entry>),
    NonePosted(Vec<(String, Option<LedgerError>)>),
}

pub fn check_batch<'a>(
    members: &'a [Entry],
    check: impl Fn(&Entry) -> Result<(), LedgerError>,
) -> BatchOutcome<'a> {
    let results: Vec<(String, Option<LedgerError>)> = members
        .iter()
        .map(|one| (one.id.to_string(), check(one).err()))
        .collect();
    if results.iter().all(|(_, failed)| failed.is_none()) {
        BatchOutcome::AllPass(members.iter().collect())
    } else {
        BatchOutcome::NonePosted(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::double_entry::check_double_entry;
    use crate::tests::{entry, line};

    #[test]
    fn one_bad_member_stops_the_whole_group() {
        let good = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let bad = entry(
            "b",
            "e2",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "4")],
        );
        assert!(matches!(
            check_batch(std::slice::from_ref(&good), check_double_entry),
            BatchOutcome::AllPass(_)
        ));
        match check_batch(&[good, bad], check_double_entry) {
            BatchOutcome::NonePosted(report) => {
                assert!(report[0].1.is_none());
                assert!(report[1].1.is_some());
            }
            other => panic!("{other:?}"),
        }
    }
}
