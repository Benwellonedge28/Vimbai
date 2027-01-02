//! A ledger taking part in a transfer between ledgers, by its identity and the entry it will write. Each participant writes its own side
//! in its own Book.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub ledger: String,
    pub entry: String,
}

pub fn distinct_participants(all: &[Participant]) -> bool {
    all.iter()
        .enumerate()
        .all(|(at, one)| all[..at].iter().all(|earlier| earlier.ledger != one.ledger))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ledger_takes_part_once_in_a_transfer() {
        let at = |ledger: &str| Participant {
            ledger: ledger.into(),
            entry: "e".into(),
        };
        assert!(distinct_participants(&[at("b1"), at("b2")]));
        assert!(!distinct_participants(&[at("b1"), at("b1")]));
    }
}
