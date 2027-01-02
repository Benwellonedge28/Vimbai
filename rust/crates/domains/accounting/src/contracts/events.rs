//! The events contract: Accounting publishes what it decided and what the ledger confirmed as separate event kinds, each
//! versioned.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Decided {
        operation: String,
        version: u32,
    },
    Confirmed {
        operation: String,
        receipt: String,
        version: u32,
    },
}

pub fn confirmed(events: &[Event], operation: &str) -> Option<String> {
    events.iter().find_map(|event| match event {
        Event::Confirmed {
            operation: held,
            receipt,
            ..
        } if held == operation => Some(receipt.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_is_not_a_confirmation() {
        let events = vec![Event::Decided {
            operation: "op-1".into(),
            version: 1,
        }];
        assert_eq!(confirmed(&events, "op-1"), None);
    }
}
