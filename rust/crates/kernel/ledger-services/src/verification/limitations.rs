//! Why a check said nothing, in words safe to show. Withheld content is never in them.

use crate::verification::result::Outcome;

pub fn reason(outcome: &Outcome) -> Option<String> {
    match outcome {
        Outcome::NotRun(why) | Outcome::Unavailable(why) => Some(why.clone()),
        Outcome::Withheld => Some("some of what this check needs is not shown to you".into()),
        _ => None,
    }
}
