//! The report snapshot contract: a report pinned to its cut, its policy editions and the receipts it used, so it reads the
//! same later.

pub struct Snapshot {
    pub report: String,
    pub cut: u64,
    pub policy_editions: Vec<(String, u32)>,
    pub receipts: Vec<String>,
}

pub fn same(first: &Snapshot, second: &Snapshot) -> bool {
    first.report == second.report
        && first.cut == second.cut
        && first.policy_editions == second.policy_editions
        && first.receipts == second.receipts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_cut_is_a_different_snapshot() {
        let first = Snapshot {
            report: "tb".into(),
            cut: 9,
            policy_editions: vec![("rev".into(), 2)],
            receipts: vec!["r1".into()],
        };
        let second = Snapshot {
            cut: 10,
            ..Snapshot {
                report: "tb".into(),
                cut: 9,
                policy_editions: vec![("rev".into(), 2)],
                receipts: vec!["r1".into()],
            }
        };
        assert!(!same(&first, &second));
    }
}
