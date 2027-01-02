//! The subsidiary sales journal: accepted sales effects. Issuing an invoice, the customer's acceptance, the cash and the
//! posting are not interchangeable; issued and accepted with no cash keeps each state and no posted label.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SaleStates {
    pub issued: bool,
    pub accepted: bool,
    pub cash_received: bool,
    pub posted: bool,
}

pub fn label(states: &SaleStates) -> Vec<&'static str> {
    [
        (states.issued, "issued"),
        (states.accepted, "accepted"),
        (states.cash_received, "cash received"),
        (states.posted, "posted"),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, name)| name)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_are_not_interchangeable() {
        assert_eq!(
            label(&SaleStates {
                issued: true,
                accepted: true,
                ..SaleStates::default()
            }),
            vec!["issued", "accepted"]
        );
    }
}
