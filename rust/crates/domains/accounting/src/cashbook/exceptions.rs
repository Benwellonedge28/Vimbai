//! Cash exceptions: missing, ambiguous and verified mismatches stay open. Equal amounts are not cleared quietly.

pub use crate::reconciliation::exceptions::Exception;

pub fn still_open(exceptions: &[(Exception, bool)]) -> usize {
    exceptions.iter().filter(|(_, resolved)| !resolved).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unresolved_exceptions_stay_open() {
        assert_eq!(
            still_open(&[
                (Exception::Unpaired, false),
                (Exception::Ambiguous(2), false),
                (Exception::CoverageGap("feb".into()), true)
            ]),
            2
        );
    }
}
