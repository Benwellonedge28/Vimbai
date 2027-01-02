//! A line may post only to an account that is in the Book's chart, open, and one that takes postings rather than a heading. The chart is
//! Accounting's; the kernel checks a line against the chart it is given.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountKind {
    Posting,
    Heading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartAccount {
    pub open: bool,
    pub kind: AccountKind,
}

pub fn check_account(
    chart: &BTreeMap<String, ChartAccount>,
    number: &str,
) -> Result<(), LedgerError> {
    let refused = |what| LedgerError::Unreadable {
        what,
        said: number.to_owned(),
    };
    let account = chart
        .get(number)
        .ok_or_else(|| refused("an account in the chart"))?;
    if !account.open {
        return Err(refused("an open account"));
    }
    if account.kind != AccountKind::Posting {
        return Err(refused("an account that takes postings"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_open_posting_account_in_the_chart_takes_a_line() {
        let chart = BTreeMap::from([
            (
                "1000".to_owned(),
                ChartAccount {
                    open: true,
                    kind: AccountKind::Posting,
                },
            ),
            (
                "1999".to_owned(),
                ChartAccount {
                    open: false,
                    kind: AccountKind::Posting,
                },
            ),
            (
                "1".to_owned(),
                ChartAccount {
                    open: true,
                    kind: AccountKind::Heading,
                },
            ),
        ]);
        assert!(check_account(&chart, "1000").is_ok());
        assert!(check_account(&chart, "1999").is_err());
        assert!(check_account(&chart, "1").is_err());
        assert!(check_account(&chart, "4000").is_err());
    }
}
