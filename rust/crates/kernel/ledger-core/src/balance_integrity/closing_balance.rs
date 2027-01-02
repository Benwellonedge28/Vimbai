//! A closing balance is the opening plus every movement in between, exactly, for one account, currency and period. A closing that was
//! read for another period, or over movements that are not all there, is not checked.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Closing {
    Agrees,
    Differs { expected: Money, observed: Money },
    NotComparable,
}

pub fn check_closing(
    opening: &Money,
    movements: &[Money],
    observed: &Money,
    same_period: bool,
    movements_complete: bool,
) -> Closing {
    if !same_period || !movements_complete {
        return Closing::NotComparable;
    }
    let expected = opening.plus(&Money::sum(movements));
    if expected == *observed {
        Closing::Agrees
    } else {
        Closing::Differs {
            expected,
            observed: observed.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_plus_movements_must_equal_the_closing_exactly() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            check_closing(&m("10"), &[m("5"), m("-2")], &m("13"), true, true),
            Closing::Agrees
        );
        assert_eq!(
            check_closing(&m("10"), &[m("5")], &m("14.999999"), true, true),
            Closing::Differs {
                expected: m("15"),
                observed: m("14.999999")
            }
        );
        assert_eq!(
            check_closing(&m("10"), &[m("5")], &m("15"), true, false),
            Closing::NotComparable
        );
    }
}
