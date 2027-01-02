//! Transactions between funds: both sides must be authorised and in scope. Fund A showing 40 sent while fund B has only a
//! notification is one observed leg and one unqualified leg, not a settled transfer.

#[derive(Debug, PartialEq, Eq)]
pub enum Legs {
    Settled,
    Unmatched { observed: &'static str },
    Neither,
}

pub fn legs(sent_observed: bool, received_observed: bool) -> Legs {
    match (sent_observed, received_observed) {
        (true, true) => Legs::Settled,
        (true, false) => Legs::Unmatched { observed: "sent" },
        (false, true) => Legs::Unmatched {
            observed: "received",
        },
        (false, false) => Legs::Neither,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_leg_is_not_settled() {
        assert_eq!(legs(true, false), Legs::Unmatched { observed: "sent" });
        assert_eq!(legs(true, true), Legs::Settled);
    }
}
