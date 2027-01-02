//! The changes of one component between two checkpoints, in sequence order.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub component: String,
    pub sequence: i64,
    pub operation: String,
}

pub fn between<'a>(
    changes: &'a [Change],
    component: &str,
    after: i64,
    through: i64,
) -> Vec<&'a Change> {
    let mut found: Vec<&Change> = changes
        .iter()
        .filter(|one| one.component == component && one.sequence > after && one.sequence <= through)
        .collect();
    found.sort_by_key(|one| one.sequence);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_are_taken_between_checkpoints_in_order() {
        let change = |seq| Change {
            component: "ledger".into(),
            sequence: seq,
            operation: format!("op-{seq}"),
        };
        let changes = [change(5), change(3), change(8)];
        let picked = between(&changes, "ledger", 3, 8);
        assert_eq!(
            picked.iter().map(|one| one.sequence).collect::<Vec<_>>(),
            [5, 8]
        );
    }
}
