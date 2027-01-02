//! Checking data brought in from another system, one question at a time: it reads, it is for this Book, its ids are the ones expected,
//! and its amounts are exact. Each answer is reported; passing one says nothing of the others.

use std::collections::BTreeSet;

use crate::monetary::amount_validation::is_plain_decimal;

#[derive(Debug, PartialEq, Eq)]
pub struct ImportCheck {
    pub readable: bool,
    pub right_book: bool,
    pub ids_match: bool,
    pub amounts_exact: bool,
}

pub fn check_import(
    readable: bool,
    book: &str,
    expected_book: &str,
    ids: &BTreeSet<String>,
    expected_ids: &BTreeSet<String>,
    amounts: &[&str],
) -> ImportCheck {
    ImportCheck {
        readable,
        right_book: book == expected_book,
        ids_match: ids == expected_ids,
        amounts_exact: amounts.iter().all(|one| is_plain_decimal(one)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_readable_file_can_still_fail_on_ids_or_amounts() {
        let ids = BTreeSet::from(["e1".to_owned()]);
        let result = check_import(
            true,
            "b",
            "b",
            &ids,
            &BTreeSet::from(["e1".to_owned(), "e2".to_owned()]),
            &["1e2"],
        );
        assert_eq!(
            result,
            ImportCheck {
                readable: true,
                right_book: true,
                ids_match: false,
                amounts_exact: false
            }
        );
    }
}
