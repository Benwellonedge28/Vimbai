//! Authorising a restore. Staging it needs a current, eligible person and a defined scope; making the restored Book live
//! is a second, separate decision.

use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Stage,
    GoLive,
}

pub fn authorise(
    step: Step,
    eligible_now: bool,
    scope_defined: bool,
    live_decision: bool,
) -> Result<(), BookError> {
    if !eligible_now || !scope_defined {
        return Err(BookError::Unauthorized(
            "A restore needs a current, eligible person and a defined scope.".into(),
        ));
    }
    if step == Step::GoLive && !live_decision {
        return Err(BookError::Unauthorized(
            "Making a restored Book live is a separate decision.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staging_does_not_make_it_live() {
        assert!(authorise(Step::Stage, true, true, false).is_ok());
        assert!(authorise(Step::GoLive, true, true, false).is_err());
        assert!(authorise(Step::GoLive, true, true, true).is_ok());
        assert!(authorise(Step::Stage, false, true, true).is_err());
    }
}
