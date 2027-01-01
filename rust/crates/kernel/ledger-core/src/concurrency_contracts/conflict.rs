//! What a writer is told when its proposal lost a race: which record moved, and that it should read again and decide again. It is never
//! told its proposal was applied.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub record: String,
    pub read_edition: u64,
    pub now_edition: u64,
}

impl Conflict {
    pub fn advice(&self) -> &'static str {
        "Read the record again and decide again; nothing was applied."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conflict_names_the_record_and_says_nothing_was_applied() {
        let clash = Conflict {
            record: "period:2027-01".into(),
            read_edition: 3,
            now_edition: 4,
        };
        assert!(clash.advice().contains("nothing was applied"));
        assert!(clash.now_edition > clash.read_edition);
    }
}
