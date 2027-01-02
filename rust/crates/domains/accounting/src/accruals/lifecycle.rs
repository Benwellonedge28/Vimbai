//! The accrual lifecycle: transitions happen against the schedule revision the caller saw, and a concurrent transition is
//! refused rather than silently overwriting evidence.

pub mod adjustments;
pub mod cancellation;
pub mod completion;
pub mod reversals;

pub fn transition(current_revision: u32, expected: u32) -> Result<u32, String> {
    if current_revision != expected {
        return Err(format!(
            "The schedule is at revision {current_revision}, not {expected}."
        ));
    }
    Ok(current_revision + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concurrent_transition_is_refused() {
        assert_eq!(transition(3, 3).unwrap(), 4);
        assert!(transition(4, 3).is_err());
    }
}
