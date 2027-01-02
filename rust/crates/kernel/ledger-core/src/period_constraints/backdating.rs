//! A backdated entry keeps both dates: the past day it takes effect and the real time it was recorded. It is allowed only under a policy
//! that permits it, and the policy is recorded with it.

use vimbai_common::temporal::CivilDate;

use crate::accounting_constraints::policy_reference::PolicyRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backdated {
    pub effective: CivilDate,
    pub recorded_on: CivilDate,
    pub allowed_by: PolicyRef,
}

pub fn backdate(
    effective: CivilDate,
    recorded_on: CivilDate,
    allowed_by: Option<PolicyRef>,
) -> Result<Option<Backdated>, LedgerError> {
    if effective >= recorded_on {
        return Ok(None);
    }
    let allowed_by = allowed_by.ok_or(LedgerError::Unreadable {
        what: "a policy that allows backdating",
        said: effective.to_string(),
    })?;
    Ok(Some(Backdated {
        effective,
        recorded_on,
        allowed_by,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backdated_entry_needs_a_policy_and_keeps_both_dates() {
        let (then, now) = (
            CivilDate::new(2027, 1, 5).unwrap(),
            CivilDate::new(2027, 2, 1).unwrap(),
        );
        assert!(backdate(then, now, None).is_err());
        let kept = backdate(then, now, Some(PolicyRef::new("late-bills", 1).unwrap()))
            .unwrap()
            .unwrap();
        assert_eq!((kept.effective, kept.recorded_on), (then, now));
        assert_eq!(backdate(now, now, None), Ok(None));
    }
}
