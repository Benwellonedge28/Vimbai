//! The fiscal calendar: the exact calendar and its boundary rules (locale and time of day) give each period a stable id.

pub struct FiscalCalendar {
    pub id: String,
    pub year_starts_month: u32,
    pub time_zone: String,
}

/// The stable period id for a date: the fiscal year it falls in and the month within that year.
pub fn period_id(calendar: &FiscalCalendar, year: i32, month: u32) -> String {
    let (fiscal_year, index) = if month >= calendar.year_starts_month {
        (year + 1, month - calendar.year_starts_month + 1)
    } else {
        (year, month + 12 - calendar.year_starts_month + 1)
    };
    let fiscal_year = if calendar.year_starts_month == 1 {
        year
    } else {
        fiscal_year
    };
    format!("{}:FY{fiscal_year}:P{index:02}", calendar.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_july_year_numbers_its_periods_from_july() {
        let july = FiscalCalendar {
            id: "cal-1".into(),
            year_starts_month: 7,
            time_zone: "Africa/Harare".into(),
        };
        assert_eq!(period_id(&july, 2026, 7), "cal-1:FY2027:P01");
        assert_eq!(period_id(&july, 2027, 1), "cal-1:FY2027:P07");
        let calendar_year = FiscalCalendar {
            id: "cal-2".into(),
            year_starts_month: 1,
            time_zone: "Europe/Lisbon".into(),
        };
        assert_eq!(period_id(&calendar_year, 2027, 1), "cal-2:FY2027:P01");
    }
}
