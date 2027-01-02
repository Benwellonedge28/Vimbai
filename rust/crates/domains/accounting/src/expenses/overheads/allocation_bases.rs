//! Overhead allocation bases for expenses: the bases cost accounting validates, shared here.

pub use crate::cost_accounting::overheads::allocation_bases::validate;

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn negative_drivers_are_refused() {
        assert!(validate(&[Money::parse("-1").unwrap()], &["hours"]).is_err());
    }
}
