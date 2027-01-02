//! Cash intercompany differences: cash in transit between members at the cut is a timing difference, not a loss.

use vimbai_common::Money;

pub fn in_transit(sent: &Money, received: &Money) -> Money {
    sent.minus(received)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_sent_but_not_received_is_in_transit() {
        assert_eq!(
            in_transit(&Money::parse("100").unwrap(), &Money::parse("60").unwrap()),
            Money::parse("40").unwrap()
        );
    }
}
