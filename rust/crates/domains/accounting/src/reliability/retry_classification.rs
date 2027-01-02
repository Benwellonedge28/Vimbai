//! Classifying a failure for retry: a transient error before commit is retried only when that is known to be safe; an
//! ambiguous submission is looked up; a conflict or an unsupported policy needs resolving.

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Retry,
    LookUpOutcome,
    Resolve,
}

pub fn classify(
    before_commit: bool,
    transient: bool,
    safe_to_retry: bool,
    ambiguous_submit: bool,
) -> Action {
    if ambiguous_submit {
        return Action::LookUpOutcome;
    }
    if before_commit && transient && safe_to_retry {
        Action::Retry
    } else {
        Action::Resolve
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ambiguous_submit_is_looked_up_not_retried() {
        assert_eq!(classify(false, true, true, true), Action::LookUpOutcome);
        assert_eq!(classify(true, true, true, false), Action::Retry);
        assert_eq!(classify(true, true, false, false), Action::Resolve);
    }
}
