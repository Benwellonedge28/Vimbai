//! Consistency (DISTRIBUTED-CONSISTENCY): a total is complete only when every scope it covers was read at an
//! authorised cut. A reading made while some scopes were out of reach says so, and never claims a complete total.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Reading {
    pub total: Money,
    pub complete: bool,
    pub missing: Vec<String>,
}

/// Add what was reachable and name what was not.
pub fn read(expected: &[&str], reached: &[(&str, Money)]) -> Reading {
    let missing: Vec<String> = expected
        .iter()
        .filter(|scope| !reached.iter().any(|(held, _)| held == *scope))
        .map(|scope| (*scope).to_owned())
        .collect();
    let total = reached
        .iter()
        .filter(|(scope, _)| expected.contains(scope))
        .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount));
    Reading {
        total,
        complete: missing.is_empty(),
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partitioned_read_is_not_complete() {
        let reading = read(
            &["harare", "lisbon"],
            &[("harare", Money::parse("10").unwrap())],
        );
        assert!(!reading.complete);
        assert_eq!(reading.missing, vec!["lisbon".to_string()]);
        assert!(read(&["harare"], &[("harare", Money::parse("10").unwrap())]).complete);
    }
}
