//! A Book's components across a change of its type. When the same owner changes a Hustle into a Sole Trader, the old
//! component versions stay recorded and the history they wrote stays traceable to them.

use super::ComponentRecord;

/// The component records after a type change: the old ones kept, the new ones added after them.
pub fn after_type_change(
    before: &[ComponentRecord],
    added: &[ComponentRecord],
) -> Vec<ComponentRecord> {
    let mut kept = before.to_vec();
    kept.extend(added.iter().filter(|one| !before.contains(one)).cloned());
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::record;
    use crate::contracts::Stage;

    #[test]
    fn a_hustle_that_becomes_a_sole_trader_keeps_its_old_versions() {
        let before = [record("ledger", 1, Stage::Applied)];
        let after = after_type_change(
            &before,
            &[
                record("ledger", 2, Stage::Applied),
                record("invoices", 1, Stage::Applied),
            ],
        );
        assert_eq!(after[0], before[0]);
        assert_eq!(after.len(), 3);
    }
}
