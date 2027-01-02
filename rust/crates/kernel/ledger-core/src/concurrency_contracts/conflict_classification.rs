//! Two requests under one operation: the same content is a safe repeat; the same content built on another revision was prepared out of
//! order; other content is a competing request. None of these is by itself a committed result.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    SameRequest,
    DifferentRevision,
    CompetingContent,
}

pub fn classify(content_a: &str, revision_a: u64, content_b: &str, revision_b: u64) -> Clash {
    if content_a != content_b {
        Clash::CompetingContent
    } else if revision_a != revision_b {
        Clash::DifferentRevision
    } else {
        Clash::SameRequest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_request_on_another_revision_is_named_as_such() {
        assert_eq!(classify("x", 1, "x", 1), Clash::SameRequest);
        assert_eq!(classify("x", 1, "x", 2), Clash::DifferentRevision);
        assert_eq!(classify("x", 1, "y", 1), Clash::CompetingContent);
    }
}
