//! Projection reconciliation: projected values are compared with totals fetched independently, and any difference is
//! kept with its kind and its source links. The same total from different sources is a mismatch.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Variance {
    None,
    Amount(Money),
    Sources {
        projected: Vec<String>,
        expected: Vec<String>,
    },
}

pub fn reconcile(projected: (&Money, &[&str]), expected: (&Money, &[&str])) -> Variance {
    if projected.1 != expected.1 {
        return Variance::Sources {
            projected: projected.1.iter().map(|id| (*id).to_owned()).collect(),
            expected: expected.1.iter().map(|id| (*id).to_owned()).collect(),
        };
    }
    let difference = projected.0.minus(expected.0);
    if difference.is_zero() {
        Variance::None
    } else {
        Variance::Amount(difference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_total_from_the_wrong_source_is_flagged() {
        let twenty = Money::parse("20").unwrap();
        assert!(matches!(
            reconcile((&twenty, &["J2"]), (&twenty, &["J1"])),
            Variance::Sources { .. }
        ));
        assert_eq!(
            reconcile((&twenty, &["J1"]), (&twenty, &["J1"])),
            Variance::None
        );
    }
}
