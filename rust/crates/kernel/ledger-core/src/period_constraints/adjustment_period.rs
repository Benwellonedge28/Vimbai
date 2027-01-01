//! An adjustment after a period closes goes in the adjustment window the Book allows, and must name the entry it adjusts and the policy
//! that permits it.

use vimbai_common::temporal::CivilDate;

use crate::accounting_constraints::policy_reference::PolicyRef;
use crate::foundation::errors::LedgerError;
use crate::temporal::valid_interval::ValidInterval;

pub fn check_adjustment(
    window: &ValidInterval,
    on: CivilDate,
    adjusts: Option<&str>,
    policy: Option<&PolicyRef>,
) -> Result<(), LedgerError> {
    if !window.holds(on) {
        return Err(LedgerError::Unreadable {
            what: "a day in the adjustment window",
            said: on.to_string(),
        });
    }
    if adjusts.is_none_or(|one| one.trim().is_empty()) {
        return Err(LedgerError::UnknownOriginal {
            entry: String::new(),
        });
    }
    policy.ok_or(LedgerError::Unreadable {
        what: "the policy allowing the adjustment",
        said: String::new(),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_needs_the_window_the_entry_it_adjusts_and_a_policy() {
        let day = |m, d| CivilDate::new(2027, m, d).unwrap();
        let window = ValidInterval::new("gregorian", day(2, 1), Some(day(2, 15))).unwrap();
        let policy = PolicyRef::new("year-end", 1).unwrap();
        assert!(check_adjustment(&window, day(2, 10), Some("e-9"), Some(&policy)).is_ok());
        assert!(check_adjustment(&window, day(2, 20), Some("e-9"), Some(&policy)).is_err());
        assert!(check_adjustment(&window, day(2, 10), None, Some(&policy)).is_err());
        assert!(check_adjustment(&window, day(2, 10), Some("e-9"), None).is_err());
    }
}
