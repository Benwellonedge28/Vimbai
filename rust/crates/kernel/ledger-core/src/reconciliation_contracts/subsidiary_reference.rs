//! A subsidiary ledger, such as the customer list, and the control account it reconciles to, linked by identity and the link's edition.
//! Two subsidiaries shown under one control account name may still link to different accounts.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryLink {
    pub subsidiary: String,
    pub control_account: String,
    pub link_edition: u32,
    /// What the control account is called on screen; not part of the link.
    pub shown_as: String,
}

impl SubsidiaryLink {
    pub fn same_control(&self, other: &Self) -> bool {
        self.control_account == other.control_account
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_subsidiaries_shown_under_one_name_can_link_to_different_accounts() {
        let a = SubsidiaryLink {
            subsidiary: "customers".into(),
            control_account: "1100".into(),
            link_edition: 1,
            shown_as: "Control A".into(),
        };
        let b = SubsidiaryLink {
            subsidiary: "tenants".into(),
            control_account: "1150".into(),
            link_edition: 1,
            shown_as: "Control A".into(),
        };
        assert_eq!(a.shown_as, b.shown_as);
        assert!(!a.same_control(&b));
    }
}
