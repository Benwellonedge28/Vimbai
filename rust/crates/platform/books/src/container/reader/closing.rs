//! Closing a read: what the reader can say about it. A read that stopped part way is incomplete, never a recovery.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadResult {
    Complete,
    Partial,
    Refused,
}

pub fn close(segments_expected: usize, segments_read: usize, refused: bool) -> ReadResult {
    if refused {
        ReadResult::Refused
    } else if segments_expected > 0 && segments_read == segments_expected {
        ReadResult::Complete
    } else {
        ReadResult::Partial
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_read_is_said_to_be_partial() {
        assert_eq!(close(3, 3, false), ReadResult::Complete);
        assert_eq!(close(3, 2, false), ReadResult::Partial);
        assert_eq!(close(3, 3, true), ReadResult::Refused);
    }
}
