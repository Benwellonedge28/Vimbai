//! An account the caller named that cannot take the posting is refused as it is. No other account is put in its place, because the
//! caller asked for that one.

use crate::account_resolution::eligibility::Ineligible;

/// The words a person reads when the account they named cannot be used, with the date that matters and nothing else.
pub fn said(number: &str, why: &Ineligible) -> String {
    match why {
        Ineligible::WrongKind { is, wanted } => {
            format!("Account {number} is {is}, and this needs {wanted}.")
        }
        Ineligible::NotYetOpen { opens } => format!("Account {number} is open from {opens}."),
        Ineligible::Closed { closed } => format!("Account {number} was closed on {closed}."),
        Ineligible::Inactive => format!("Account {number} is not in use."),
        Ineligible::Heading => {
            format!("Account {number} only groups other accounts; post to one of them.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_account_is_named_with_its_date() {
        assert_eq!(
            said(
                "6100",
                &Ineligible::Closed {
                    closed: "2026-06-30".into()
                }
            ),
            "Account 6100 was closed on 2026-06-30."
        );
    }
}
