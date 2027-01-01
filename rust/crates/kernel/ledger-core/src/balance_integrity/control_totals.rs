//! A subsidiary ledger against its control account. Equal figures count only when the subsidiary's list of members is complete; a
//! difference is given exactly.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum ControlCheck {
    Agrees,
    Differs { control: Money, members: Money },
    MembersIncomplete,
}

pub fn check_control(control: &Money, members: &[Money], members_complete: bool) -> ControlCheck {
    if !members_complete {
        return ControlCheck::MembersIncomplete;
    }
    let total = Money::sum(members);
    if total == *control {
        ControlCheck::Agrees
    } else {
        ControlCheck::Differs {
            control: control.clone(),
            members: total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_totals_over_an_incomplete_list_do_not_agree() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            check_control(&money("10"), &[money("4"), money("6")], true),
            ControlCheck::Agrees
        );
        assert_eq!(
            check_control(&money("10"), &[money("4"), money("6")], false),
            ControlCheck::MembersIncomplete
        );
        assert_eq!(
            check_control(&money("10"), &[money("4")], true),
            ControlCheck::Differs {
                control: money("10"),
                members: money("4")
            }
        );
    }
}
