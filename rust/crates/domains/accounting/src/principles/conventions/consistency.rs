//! Consistency: methods are compared across periods and any approved change is stated. Keeping a method stable never
//! means keeping an error.

#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Same,
    ApprovedChange { from: String, to: String },
    UnapprovedChange,
    ErrorCorrection { from: String, to: String },
}

pub fn compare(
    previous: &str,
    current: &str,
    approved: bool,
    previous_was_error: bool,
) -> Comparison {
    if previous == current {
        Comparison::Same
    } else if previous_was_error {
        Comparison::ErrorCorrection {
            from: previous.into(),
            to: current.into(),
        }
    } else if approved {
        Comparison::ApprovedChange {
            from: previous.into(),
            to: current.into(),
        }
    } else {
        Comparison::UnapprovedChange
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_stated_and_an_error_is_corrected() {
        assert_eq!(compare("fifo", "fifo", false, false), Comparison::Same);
        assert_eq!(
            compare("fifo", "average", false, false),
            Comparison::UnapprovedChange
        );
        assert!(matches!(
            compare("fifo", "average", true, false),
            Comparison::ApprovedChange { .. }
        ));
        assert!(matches!(
            compare("wrong", "fifo", false, true),
            Comparison::ErrorCorrection { .. }
        ));
    }
}
