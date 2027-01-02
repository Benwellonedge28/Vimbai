//! Events after the reporting date: adjusting and non-adjusting events are told apart using the reporting date and the
//! date the statements were authorised.

#[derive(Debug, PartialEq, Eq)]
pub enum Treatment {
    Adjusting,
    NonAdjusting,
    OutOfWindow,
}

pub fn treat(
    event_on: &str,
    condition_existed_at_reporting_date: bool,
    reporting_date: &str,
    authorised_on: &str,
) -> Treatment {
    if event_on <= reporting_date || event_on > authorised_on {
        return Treatment::OutOfWindow;
    }
    if condition_existed_at_reporting_date {
        Treatment::Adjusting
    } else {
        Treatment::NonAdjusting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_and_the_condition_decide() {
        assert_eq!(
            treat("2027-02-10", true, "2026-12-31", "2027-03-01"),
            Treatment::Adjusting
        );
        assert_eq!(
            treat("2027-02-10", false, "2026-12-31", "2027-03-01"),
            Treatment::NonAdjusting
        );
        assert_eq!(
            treat("2027-03-05", true, "2026-12-31", "2027-03-01"),
            Treatment::OutOfWindow
        );
    }
}
