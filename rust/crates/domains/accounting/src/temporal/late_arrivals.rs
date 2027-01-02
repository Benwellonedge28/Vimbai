//! Late arrivals: the period and adjustment decision is applied, and a correction candidate is produced where needed. The
//! closed period is never overwritten; February as known before March stays as it was.

#[derive(Debug, PartialEq, Eq)]
pub enum Placement {
    InPeriod(String),
    CorrectionIn { current: String, corrects: String },
}

pub fn place(effective_period: &str, period_closed: bool, current_period: &str) -> Placement {
    if period_closed {
        Placement::CorrectionIn {
            current: current_period.into(),
            corrects: effective_period.into(),
        }
    } else {
        Placement::InPeriod(effective_period.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_period_gets_a_correction_not_an_edit() {
        assert_eq!(
            place("2027-02", true, "2027-03"),
            Placement::CorrectionIn {
                current: "2027-03".into(),
                corrects: "2027-02".into()
            }
        );
        assert_eq!(
            place("2027-02", false, "2027-03"),
            Placement::InPeriod("2027-02".into())
        );
    }
}
