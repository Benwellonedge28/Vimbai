//! Submitting effects: each authorised effect goes only under its original key. After an uncertain reply the
//! authoritative outcome is asked for before anything is sent again.

#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Send,
    AskOutcome,
    Done,
}

pub fn next(sent_before: bool, reply: Option<bool>) -> Next {
    match (sent_before, reply) {
        (false, _) => Next::Send,
        (true, None) => Next::AskOutcome,
        (true, Some(_)) => Next::Done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_uncertain_reply_is_asked_about_not_resent() {
        assert_eq!(next(true, None), Next::AskOutcome);
        assert_eq!(next(false, None), Next::Send);
    }
}
