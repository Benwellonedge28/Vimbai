//! Termination benefits: an approved termination obligation is kept apart from a forecast and from the cash actually
//! paid out.

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Forecast,
    Obligation,
    Settled,
}

pub fn status(approved: bool, communicated: bool, paid: bool) -> Status {
    match (approved && communicated, paid) {
        (_, true) => Status::Settled,
        (true, false) => Status::Obligation,
        (false, false) => Status::Forecast,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_not_communicated_is_a_forecast() {
        assert_eq!(status(true, false, false), Status::Forecast);
        assert_eq!(status(true, true, false), Status::Obligation);
    }
}
