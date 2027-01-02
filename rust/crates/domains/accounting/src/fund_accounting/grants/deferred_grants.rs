//! Deferred grants: what was received and not yet earned is tracked apart from what was only pledged and from revenue
//! released in proportion.

use vimbai_common::Money;

pub struct GrantPosition {
    pub pledged: Money,
    pub received: Money,
    pub released: Money,
}

impl GrantPosition {
    pub fn deferred(&self) -> Money {
        self.received.minus(&self.released).max_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_not_added_together() {
        let money = |text: &str| Money::parse(text).unwrap();
        let position = GrantPosition {
            pledged: money("500"),
            received: money("300"),
            released: money("100"),
        };
        assert_eq!(position.deferred(), money("200"));
        assert_eq!(position.pledged, money("500"));
    }
}
