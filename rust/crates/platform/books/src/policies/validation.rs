//! Checking a Book's policy records: each names a policy and an edition, is bound to one Book, and a Book's type plays no
//! part in which policies it may declare.

use super::PolicyRecord;
use crate::errors::BookError;

pub fn check(record: &PolicyRecord) -> Result<(), BookError> {
    if record.policy.trim().is_empty() {
        return Err(BookError::InvalidDescriptor(
            "A policy record names the policy it follows.".into(),
        ));
    }
    if record.edition == 0 {
        return Err(BookError::InvalidDescriptor(
            "A policy record names an edition, starting at 1.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::{record, Category};

    #[test]
    fn a_record_names_its_policy_and_edition() {
        let good = record(Category::Backup, Stage::Applied, true);
        assert!(check(&good).is_ok());
        assert!(check(&PolicyRecord {
            policy: " ".into(),
            ..good.clone()
        })
        .is_err());
        assert!(check(&PolicyRecord { edition: 0, ..good }).is_err());
    }
}
