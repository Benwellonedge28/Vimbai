//! Entries sent together may depend on each other, such as a reversal on its original. Every dependency must be in the batch or already
//! held, and no entry may depend on itself through others. The order they run in is left to the caller.

use std::collections::{BTreeMap, BTreeSet};

use crate::foundation::errors::LedgerError;

pub fn check_dependencies(
    batch: &BTreeMap<String, Vec<String>>,
    held: &BTreeSet<String>,
) -> Result<(), LedgerError> {
    for needs in batch.values() {
        if let Some(missing) = needs
            .iter()
            .find(|one| !batch.contains_key(*one) && !held.contains(*one))
        {
            return Err(LedgerError::UnknownOriginal {
                entry: missing.clone(),
            });
        }
    }
    let mut done = BTreeSet::new();
    for start in batch.keys() {
        let mut path = BTreeSet::new();
        visit(start, batch, &mut path, &mut done)?;
    }
    Ok(())
}

fn visit<'a>(
    at: &'a str,
    batch: &'a BTreeMap<String, Vec<String>>,
    path: &mut BTreeSet<&'a str>,
    done: &mut BTreeSet<&'a str>,
) -> Result<(), LedgerError> {
    if done.contains(at) {
        return Ok(());
    }
    if !path.insert(at) {
        return Err(LedgerError::Unreadable {
            what: "a batch without a loop of dependencies",
            said: at.to_owned(),
        });
    }
    for next in batch.get(at).into_iter().flatten() {
        visit(next, batch, path, done)?;
    }
    path.remove(at);
    done.insert(at);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_original_and_a_loop_are_both_refused() {
        let held = BTreeSet::from(["old".to_owned()]);
        let fine = BTreeMap::from([
            ("e2".to_owned(), vec!["e1".to_owned()]),
            ("e1".to_owned(), vec!["old".to_owned()]),
        ]);
        assert!(check_dependencies(&fine, &held).is_ok());
        let missing = BTreeMap::from([("e2".to_owned(), vec!["gone".to_owned()])]);
        assert!(check_dependencies(&missing, &held).is_err());
        let looped = BTreeMap::from([
            ("a".to_owned(), vec!["b".to_owned()]),
            ("b".to_owned(), vec!["a".to_owned()]),
        ]);
        assert!(check_dependencies(&looped, &held).is_err());
    }
}
