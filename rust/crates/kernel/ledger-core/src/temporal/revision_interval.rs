//! How long a version of a record was the known one: from the position it was recorded at until the position a newer version replaced
//! it. A version not replaced is still known; nothing closes it by the clock.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Known {
    pub from: u64,
    pub until: Option<u64>,
}

impl Known {
    pub fn known_at(&self, position: u64) -> bool {
        self.from <= position && self.until.is_none_or(|end| position < end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replaced_version_was_known_until_its_replacement_and_a_current_one_still_is() {
        let old = Known {
            from: 3,
            until: Some(9),
        };
        let current = Known {
            from: 9,
            until: None,
        };
        assert!(old.known_at(8) && !old.known_at(9));
        assert!(current.known_at(9) && current.known_at(1_000_000));
    }
}
