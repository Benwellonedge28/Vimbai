//! Group accounting: consolidating member Books into a group. Group treatment is owned here and never edits a member's
//! Book; eliminations and adjustments exist only at group level.

pub mod account_mapping;
pub mod business_combinations;
pub mod changes_in_control;
pub mod consolidated_statements;
pub mod control_assessment;
pub mod eliminations;
pub mod equity_method;
pub mod foreign_operations;
pub mod intercompany;
pub mod noncontrolling_interests;
pub mod ownership_interests;
pub mod policy_alignment;
pub mod reporting_date_alignment;
pub mod reporting_group;
pub mod scope;

/// A group-level adjustment: it names the group, and no member Book is touched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupAdjustment {
    pub group: String,
    pub kind: String,
    pub member_books_changed: Vec<String>,
}

pub fn adjustment(group: &str, kind: &str) -> GroupAdjustment {
    GroupAdjustment {
        group: group.into(),
        kind: kind.into(),
        member_books_changed: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_adjustments_never_change_member_books() {
        assert!(adjustment("group-g", "elimination")
            .member_books_changed
            .is_empty());
    }
}
