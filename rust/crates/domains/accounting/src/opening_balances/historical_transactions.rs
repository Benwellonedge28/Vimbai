//! Historical transactions: recorded history is kept unchanged. Movements are never invented from balances to fill a gap.

use vimbai_common::Money;

pub fn movements(recorded: &[Money], _opening: &Money, _closing: &Money) -> Vec<Money> {
    recorded.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_movement_is_made_up() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(movements(&[], &money("100"), &money("150")).is_empty());
    }
}
