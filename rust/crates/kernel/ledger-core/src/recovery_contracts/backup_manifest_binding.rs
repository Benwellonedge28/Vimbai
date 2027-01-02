//! A backup's manifest says what it should hold. What counts is what an inspection of the archive found, restored somewhere apart; a
//! manifest alone proves nothing about the archive.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum BackupCheck {
    Verified,
    Missing(Vec<String>),
    NotInspected,
}

pub fn check_backup(
    expected: &BTreeSet<String>,
    inspected: Option<&BTreeSet<String>>,
) -> BackupCheck {
    let Some(found) = inspected else {
        return BackupCheck::NotInspected;
    };
    let missing: Vec<String> = expected.difference(found).cloned().collect();
    if missing.is_empty() {
        BackupCheck::Verified
    } else {
        BackupCheck::Missing(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_without_an_inspection_verifies_nothing() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            check_backup(&set(&["e1", "e2"]), None),
            BackupCheck::NotInspected
        );
        assert_eq!(
            check_backup(&set(&["e1", "e2"]), Some(&set(&["e1"]))),
            BackupCheck::Missing(vec!["e2".into()])
        );
        assert_eq!(
            check_backup(&set(&["e1"]), Some(&set(&["e1"]))),
            BackupCheck::Verified
        );
    }
}
