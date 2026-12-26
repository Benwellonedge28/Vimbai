//! Days and moments.

use vimbai_common::temporal::{read_date, read_moment, DatePeriod};

use super::{Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    (|| match case.operation.as_str() {
        "date" => Ok(Some(read_date(case.text("date"))?.to_string())),
        "days_until" => {
            let (from, to) = (read_date(case.text("from"))?, read_date(case.text("to"))?);
            Ok(Some(from.days_until(to).to_string()))
        }
        "moment" => Ok(Some(
            read_moment(case.text("moment"))?.instant()?.to_string(),
        )),
        // periods that follow one another: their days, and the days from the first to the last
        "adjoining" => {
            let dates: Result<Vec<_>, _> = case.list("starts").into_iter().map(read_date).collect();
            let dates = dates?;
            let mut days = 0;
            let mut before: Option<DatePeriod> = None;
            for pair in dates.windows(2) {
                let period = DatePeriod::before(pair[0], pair[1])?.expect("not empty");
                assert!(before.is_none_or(|before| {
                    before.is_followed_by(period) && !before.overlaps(period)
                }));
                days += period.days();
                before = Some(period);
            }
            let whole = dates[0].days_until(dates[dates.len() - 1]);
            Ok(Some(format!("{days} of {whole}")))
        }
        _ => Ok(None),
    })()
    .transpose()
}
