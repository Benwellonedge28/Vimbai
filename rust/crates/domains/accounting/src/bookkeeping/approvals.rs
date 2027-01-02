//! Approvals in bookkeeping: bound to the exact request revision and its intended effect. An approval of R1 is kept as
//! history when R2 changes the amount, and R2 needs its own.

pub fn approved(approved_revision: Option<u32>, current_revision: u32) -> bool {
    approved_revision == Some(current_revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_material_change_needs_a_fresh_approval() {
        assert!(approved(Some(1), 1));
        assert!(!approved(Some(1), 2));
    }
}
