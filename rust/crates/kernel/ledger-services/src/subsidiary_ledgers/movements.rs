//! A subsidiary ledger's movements, in the keeper's order by its own keys. A delivery seen twice is kept once; a correction, with its
//! own key, is kept.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub key: String,
    pub member: String,
    pub day: String,
    pub amount: Money,
}

pub fn deduplicated(mut movements: Vec<Movement>) -> Vec<Movement> {
    movements.sort_by(|one, two| one.day.cmp(&two.day).then(one.key.cmp(&two.key)));
    movements.dedup_by(|one, two| one.key == two.key);
    movements
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_delivery_is_kept_once_and_a_correction_is_kept() {
        let movement = |key: &str, amount: &str| Movement {
            key: key.into(),
            member: "a".into(),
            day: "2026-01-01".into(),
            amount: Money::parse(amount).unwrap(),
        };
        let kept = deduplicated(vec![
            movement("m1", "5"),
            movement("m1", "5"),
            movement("m1-fix", "-5"),
        ]);
        assert_eq!(kept.len(), 2);
    }
}
