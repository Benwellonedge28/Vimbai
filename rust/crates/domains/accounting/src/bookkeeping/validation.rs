//! Validating a bookkeeping command: shape, scope, policy, amount and lifecycle are checked separately, in a fixed order,
//! before anything happens. A missing currency and a missing receipt give two separate outcomes.

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Failure {
    Shape(String),
    Scope(String),
    Policy(String),
    Amount(String),
    Lifecycle(String),
}

pub fn first(mut failures: Vec<Failure>) -> Option<Failure> {
    failures.sort();
    failures.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_come_in_a_fixed_order() {
        assert_eq!(
            first(vec![
                Failure::Amount("no currency".into()),
                Failure::Scope("wrong book".into())
            ]),
            Some(Failure::Scope("wrong book".into()))
        );
        assert_eq!(first(vec![]), None);
    }
}
