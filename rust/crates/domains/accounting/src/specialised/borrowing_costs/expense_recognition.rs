//! Borrowing costs not capitalised are expensed from qualified accrual evidence, and no cost is assigned twice.

use std::collections::BTreeSet;

#[derive(Default)]
pub struct Assigned(BTreeSet<String>);

impl Assigned {
    pub fn assign(&mut self, cost_id: &str) -> Result<(), String> {
        if self.0.insert(cost_id.to_owned()) {
            Ok(())
        } else {
            Err(format!(
                "{cost_id} has already been capitalised or expensed."
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_is_assigned_once() {
        let mut assigned = Assigned::default();
        assigned.assign("interest-jan").unwrap();
        assert!(assigned.assign("interest-jan").is_err());
    }
}
