//! Checking an entry's accounting again later, under the policy edition it was recorded with. If that edition is not available the check
//! is reported as not run, never as a pass under today's policy.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;

#[derive(Debug, PartialEq, Eq)]
pub enum Recheck {
    Passed,
    Failed(LedgerError),
    NotRun { recorded: StateEdition },
}

pub fn recheck(
    recorded: StateEdition,
    available: &[StateEdition],
    run: impl FnOnce() -> Result<(), LedgerError>,
) -> Recheck {
    if !available.contains(&recorded) {
        return Recheck::NotRun { recorded };
    }
    match run() {
        Ok(()) => Recheck::Passed,
        Err(why) => Recheck::Failed(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_policy_edition_no_longer_held_means_the_check_did_not_run() {
        assert_eq!(
            recheck(StateEdition(2), &[StateEdition(3)], || Ok(())),
            Recheck::NotRun {
                recorded: StateEdition(2)
            }
        );
        assert_eq!(
            recheck(StateEdition(3), &[StateEdition(3)], || Ok(())),
            Recheck::Passed
        );
    }
}
