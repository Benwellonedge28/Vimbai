//! Reusing an earlier verification: only for the same Book, only up to the point it reached, and only while the head it recorded is still
//! the entry at that point. Otherwise the earlier result stays on record and the history is checked again.

use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarlierCheck {
    pub book: String,
    pub through: u64,
    pub head: Digest,
}

/// Where a new walk may start: after the earlier check, if it still holds.
pub fn resume_after(
    earlier: &EarlierCheck,
    book: &str,
    digest_now_at_through: Option<Digest>,
) -> u64 {
    if earlier.book == book && digest_now_at_through == Some(earlier.head) {
        earlier.through
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn an_earlier_check_is_reused_only_while_its_head_is_still_there() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let earlier = EarlierCheck {
            book: "b".into(),
            through: 40,
            head: digest(4),
        };
        assert_eq!(resume_after(&earlier, "b", Some(digest(4))), 40);
        assert_eq!(resume_after(&earlier, "b", Some(digest(5))), 0);
        assert_eq!(resume_after(&earlier, "c", Some(digest(4))), 0);
    }
}
