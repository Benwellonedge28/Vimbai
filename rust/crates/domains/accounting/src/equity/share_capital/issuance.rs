//! Share issuance: recognised only when approved and observed on its own, with the consideration. Subscribed and paid are
//! separate; a notice for five units with no confirmed register change stays a notice.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Issue {
    NoticeOnly { units: Money },
    Recognised { subscribed: Money, paid: Money },
}

pub fn issue(
    units: &Money,
    register_confirmed: bool,
    approved: bool,
    subscribed: &Money,
    paid: &Money,
) -> Issue {
    if register_confirmed && approved {
        Issue::Recognised {
            subscribed: subscribed.clone(),
            paid: paid.clone(),
        }
    } else {
        Issue::NoticeOnly {
            units: units.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_is_not_an_issue() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            issue(&money("5"), false, true, &money("50"), &money("20")),
            Issue::NoticeOnly { units: money("5") }
        );
        assert_eq!(
            issue(&money("5"), true, true, &money("50"), &money("20")),
            Issue::Recognised {
                subscribed: money("50"),
                paid: money("20")
            }
        );
    }
}
