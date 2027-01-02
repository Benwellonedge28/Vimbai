//! Commitments: enforceable commitments still outstanding, kept apart from forecasts and from liabilities already booked.

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Commitment,
    Forecast,
    BookedLiability,
}

pub fn kind(enforceable: bool, booked: bool) -> Kind {
    match (enforceable, booked) {
        (_, true) => Kind::BookedLiability,
        (true, false) => Kind::Commitment,
        (false, false) => Kind::Forecast,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forecast_is_not_a_commitment() {
        assert_eq!(kind(false, false), Kind::Forecast);
        assert_eq!(kind(true, false), Kind::Commitment);
        assert_eq!(kind(true, true), Kind::BookedLiability);
    }
}
