//! Revenue for the statement: recognised revenue with durable posting evidence. Deferred and proposed amounts are kept
//! out and shown apart.

use vimbai_common::Money;

use super::super::super::Figure;

pub enum State {
    Recognised,
    Deferred,
    Proposed,
}

pub fn revenue(items: &[(State, Money, bool)]) -> (Figure, Money) {
    let mut recognised = Money::zero();
    let mut set_aside = Money::zero();
    let mut unposted = Vec::new();
    for (index, (state, amount, durable)) in items.iter().enumerate() {
        match state {
            State::Recognised if *durable => recognised = recognised.plus(amount),
            State::Recognised => {
                unposted.push(format!("revenue item {index} has no posting receipt"))
            }
            State::Deferred | State::Proposed => set_aside = set_aside.plus(amount),
        }
    }
    let figure = if unposted.is_empty() {
        Figure::Qualified(recognised)
    } else {
        Figure::Incomplete {
            known: recognised,
            missing: unposted,
        }
    };
    (figure, set_aside)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_revenue_is_kept_out() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (figure, aside) = revenue(&[
            (State::Recognised, money("85"), true),
            (State::Deferred, money("15"), true),
        ]);
        assert_eq!(figure, Figure::money("85"));
        assert_eq!(aside, money("15"));
        assert!(revenue(&[(State::Recognised, money("5"), false)])
            .0
            .qualified()
            .is_none());
    }
}
