//! Reconciling a migration: the target holds exactly the source's (id, owner) pairs. The same number of Books with the
//! wrong owners blocks the migration from being marked done.

use std::collections::BTreeSet;

use super::SourceBook;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reconciled {
    Matched,
    Blocked { wrong: Vec<String> },
}

pub fn reconcile(source: &[SourceBook], target: &[SourceBook]) -> Reconciled {
    let target_pairs: BTreeSet<(&str, &str)> = target
        .iter()
        .map(|book| (book.id.as_str(), book.owner.as_str()))
        .collect();
    let wrong: Vec<String> = source
        .iter()
        .filter(|book| !target_pairs.contains(&(book.id.as_str(), book.owner.as_str())))
        .map(|book| book.id.clone())
        .collect();
    if wrong.is_empty() && source.len() == target.len() {
        Reconciled::Matched
    } else {
        Reconciled::Blocked { wrong }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_counts_with_wrong_owners_are_blocked() {
        let book = |id: &str, owner: &str| SourceBook {
            id: id.into(),
            owner: owner.into(),
            type_or_tier: "personal".into(),
        };
        let source = [book("a", "rudo"), book("b", "tariro")];
        let crossed = [book("a", "tariro"), book("b", "rudo")];
        assert_eq!(
            reconcile(&source, &crossed),
            Reconciled::Blocked {
                wrong: vec!["a".into(), "b".into()]
            }
        );
        assert_eq!(reconcile(&source, &source), Reconciled::Matched);
    }
}
