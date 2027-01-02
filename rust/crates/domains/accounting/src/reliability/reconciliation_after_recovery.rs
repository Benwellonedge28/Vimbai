//! Reconciling after recovery: the restored source ids, the totals by currency and the original posting receipts are
//! compared before writing is allowed again. An archive showing USD 20 linked to O2 when the manifest expects O1 stays
//! blocked.

use vimbai_common::Money;

pub fn writable(
    expected: &[(&str, &str, Money)],
    restored: &[(&str, &str, Money)],
) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for (source, receipt, amount) in expected {
        match restored.iter().find(|(held, _, _)| held == source) {
            None => problems.push(format!("{source} is missing")),
            Some((_, held_receipt, held_amount)) => {
                if held_receipt != receipt {
                    problems.push(format!("{source} links to {held_receipt}, not {receipt}"));
                }
                if held_amount != amount {
                    problems.push(format!("{source} amount differs"));
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_amounts_with_the_wrong_link_stay_blocked() {
        let twenty = Money::parse("20").unwrap();
        assert_eq!(
            writable(
                &[("A", "O1", twenty.clone())],
                &[("A", "O2", twenty.clone())]
            )
            .unwrap_err(),
            vec!["A links to O2, not O1".to_string()]
        );
        assert!(writable(&[("A", "O1", twenty.clone())], &[("A", "O1", twenty)]).is_ok());
    }
}
