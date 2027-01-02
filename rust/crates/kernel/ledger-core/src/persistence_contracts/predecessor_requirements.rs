//! Each stored entry names its predecessor, and the store keeps that name. Being at the next position does not prove an entry follows
//! the one before; only the named predecessor does.

#[derive(Debug, PartialEq, Eq)]
pub struct PredecessorCheck {
    pub position: u64,
    pub named: String,
    pub expected: String,
}

impl PredecessorCheck {
    pub fn holds(&self) -> bool {
        self.named == self.expected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_position_naming_another_predecessor_is_a_mismatch() {
        let row = PredecessorCheck {
            position: 21,
            named: "P9".into(),
            expected: "P8".into(),
        };
        assert!(!row.holds());
        assert_eq!(row.named, "P9");
    }
}
