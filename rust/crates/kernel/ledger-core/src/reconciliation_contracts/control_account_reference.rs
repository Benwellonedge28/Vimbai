//! The control account a subsidiary ledger reconciles to, by number in the Book's chart. Matching totals do not make an account the
//! control account; the link does.

use crate::reconciliation_contracts::subsidiary_reference::SubsidiaryLink;

pub fn control_of<'a>(links: &'a [SubsidiaryLink], subsidiary: &str) -> Option<&'a str> {
    links
        .iter()
        .find(|one| one.subsidiary == subsidiary)
        .map(|one| one.control_account.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_control_account_comes_from_the_link() {
        let links = [SubsidiaryLink {
            subsidiary: "customers".into(),
            control_account: "1100".into(),
            link_edition: 1,
            shown_as: "Debtors".into(),
        }];
        assert_eq!(control_of(&links, "customers"), Some("1100"));
        assert_eq!(control_of(&links, "suppliers"), None);
    }
}
