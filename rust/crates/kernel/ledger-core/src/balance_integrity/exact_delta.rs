//! The signed change between two balances in one currency, exactly. If either side is unknown the change is unknown, and which side is
//! missing is kept.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Delta {
    Known(Money),
    Unknown {
        before_missing: bool,
        after_missing: bool,
    },
}

pub fn delta(before: Option<&Money>, after: Option<&Money>) -> Delta {
    match (before, after) {
        (Some(before), Some(after)) => Delta::Known(after.minus(before)),
        _ => Delta::Unknown {
            before_missing: before.is_none(),
            after_missing: after.is_none(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_from_an_unknown_balance_is_unknown_not_the_whole_after() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            delta(Some(&m("10")), Some(&m("7.5"))),
            Delta::Known(m("-2.5"))
        );
        assert_eq!(
            delta(None, Some(&m("7.5"))),
            Delta::Unknown {
                before_missing: true,
                after_missing: false
            }
        );
    }
}
