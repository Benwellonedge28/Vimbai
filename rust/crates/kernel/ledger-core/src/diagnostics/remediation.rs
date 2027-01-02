//! A plain next step for each kind of refusal. It is advice for the person; the kernel never carries it out.

use crate::diagnostics::error_codes::ErrorKind;

pub fn next_step(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Invalid => "Correct the entry and send it again.",
        ErrorKind::Conflict => "Read what is already recorded before sending anything more.",
        ErrorKind::Incomplete => {
            "Send the missing record or evidence; nothing has been decided yet."
        }
        ErrorKind::Unsupported => "Use a version this ledger knows, or update the app.",
        ErrorKind::Exhausted => {
            "Try again with a smaller request or more room; nothing has been decided yet."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_own_step_and_the_two_without_a_conclusion_say_so() {
        let all = [
            ErrorKind::Invalid,
            ErrorKind::Conflict,
            ErrorKind::Incomplete,
            ErrorKind::Unsupported,
            ErrorKind::Exhausted,
        ];
        for (at, one) in all.iter().enumerate() {
            for other in &all[at + 1..] {
                assert_ne!(next_step(*one), next_step(*other));
            }
            assert_eq!(
                next_step(*one).contains("nothing has been decided"),
                one.is_no_conclusion()
            );
        }
    }
}
