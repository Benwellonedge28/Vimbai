//! Expense costing methods: Costing owns attribution and Calculations owns the formulas, so the methods are the ones cost
//! accounting already qualified, exposed here without a second cost engine.

pub use crate::cost_accounting::methods::{
    activity_based, job_costing, process_costing, resolve, standard_costing,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_methods_are_shared_not_copied() {
        assert_eq!(resolve(&[("job", 1)]).unwrap(), ("job", 1));
    }
}
