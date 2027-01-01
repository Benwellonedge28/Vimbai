//! A capped run and an uncapped run over the same items agree on everything the capped run examined, and the capped run stays marked
//! incomplete. Partial work never upgrades to a full result.

use crate::resource_management::validation_cost::CheckOutcome;

#[derive(Debug, PartialEq, Eq)]
pub enum Agreement {
    Agrees { complete: bool },
    Differs { at: usize },
}

pub fn compare(capped: &[CheckOutcome], uncapped: &[CheckOutcome]) -> Agreement {
    for (at, (one, other)) in capped.iter().zip(uncapped).enumerate() {
        if *one != CheckOutcome::NotRun && one != other {
            return Agreement::Differs { at };
        }
    }
    let complete =
        capped.len() == uncapped.len() && capped.iter().all(|one| *one != CheckOutcome::NotRun);
    Agreement::Agrees { complete }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capped_run_agrees_on_what_it_read_and_stays_incomplete() {
        let uncapped = [
            CheckOutcome::Passed,
            CheckOutcome::Passed,
            CheckOutcome::Passed,
        ];
        let capped = [
            CheckOutcome::Passed,
            CheckOutcome::Passed,
            CheckOutcome::NotRun,
        ];
        assert_eq!(
            compare(&capped, &uncapped),
            Agreement::Agrees { complete: false }
        );
        assert_eq!(
            compare(&uncapped, &uncapped),
            Agreement::Agrees { complete: true }
        );
        assert_eq!(
            compare(
                &[CheckOutcome::NotRun, CheckOutcome::Passed],
                &uncapped[..2]
            ),
            Agreement::Agrees { complete: false }
        );
    }
}
