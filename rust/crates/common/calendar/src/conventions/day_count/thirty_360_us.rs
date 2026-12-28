//! Days between two dates when every month has 30, in the five ways that is done. They differ only at the end of a month.

use vimbai_common::temporal::{days_in_month, CivilDate};

#[derive(Clone, Copy)]
pub(super) enum Thirty {
    Bond,
    Us,
    European,
    Isda { contract_ends: CivilDate },
    EuropeanPlus,
}

fn ends_its_month(day: CivilDate) -> bool {
    days_in_month(day.year(), day.month()) == Ok(day.day())
}

pub(super) fn thirty_360(kind: Thirty, from: CivilDate, to: CivilDate) -> i64 {
    // two dates that are the same are no days apart in every way of counting
    if from == to {
        return 0;
    }
    let ends_february = |day: CivilDate| day.month() == 2 && ends_its_month(day);
    let (mut first, mut last) = (i64::from(from.day()), i64::from(to.day()));
    match kind {
        Thirty::Bond | Thirty::Us => {
            if matches!(kind, Thirty::Us) && ends_february(from) {
                if ends_february(to) {
                    last = 30;
                }
                first = 30;
            }
            first = first.min(30);
            if last == 31 && first == 30 {
                last = 30;
            }
        }
        Thirty::European => {
            first = first.min(30);
            last = last.min(30);
        }
        Thirty::Isda { contract_ends } => {
            if ends_its_month(from) {
                first = 30;
            }
            if ends_its_month(to) && !(to == contract_ends && to.month() == 2) {
                last = 30;
            }
        }
        // the 31st as the 1st of the next month is one day after the 30th, which 31 is already
        Thirty::EuropeanPlus => first = first.min(30),
    }
    360 * (i64::from(to.year()) - i64::from(from.year()))
        + 30 * (i64::from(to.month()) - i64::from(from.month()))
        + (last - first)
}
