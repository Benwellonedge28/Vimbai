//! A request sent again with the same operation and the same content is a retry of the first, not a second request. An old answer to it
//! is not permission to send something new.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replay {
    Retry,
    Changed,
    New,
}

pub fn classify_replay(seen: Option<(&str, &str)>, operation: &str, content: &str) -> Replay {
    match seen {
        Some((op, body)) if op == operation && body == content => Replay::Retry,
        Some((op, _)) if op == operation => Replay::Changed,
        _ => Replay::New,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_operation_with_other_content_is_not_a_retry() {
        assert_eq!(classify_replay(Some(("op", "x")), "op", "x"), Replay::Retry);
        assert_eq!(
            classify_replay(Some(("op", "x")), "op", "y"),
            Replay::Changed
        );
        assert_eq!(classify_replay(None, "op", "x"), Replay::New);
    }
}
