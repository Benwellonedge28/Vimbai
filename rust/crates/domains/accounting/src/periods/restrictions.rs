//! Period restrictions: whether an operation is allowed in the period's state and policy, checked with compare-and-set
//! against the version seen. A check made before a concurrent close is declined, and the original date is kept.

use super::lifecycle::State;

pub fn allowed(
    state: State,
    operation: &str,
    seen_version: u32,
    current_version: u32,
) -> Result<(), String> {
    if seen_version != current_version {
        return Err("The period changed after the check; the write is declined.".into());
    }
    match (state, operation) {
        (State::Open | State::Reopened, _) => Ok(()),
        (State::Closing, "adjustment") => Ok(()),
        (_, operation) => Err(format!(
            "{operation} is not allowed while the period is {state:?}."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_check_is_declined() {
        assert!(allowed(State::Open, "post", 3, 3).is_ok());
        assert!(allowed(State::Open, "post", 3, 4).is_err());
        assert!(allowed(State::Closed, "post", 5, 5).is_err());
    }
}
