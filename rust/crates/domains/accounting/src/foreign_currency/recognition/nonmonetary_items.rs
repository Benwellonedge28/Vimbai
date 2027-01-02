//! Non-monetary items: measured at the historical or current rate the approved policy chooses. They are not revalued each
//! period like monetary items.

#[derive(Debug, PartialEq, Eq)]
pub enum RateBasis {
    Historical,
    AtValuationDate,
}

pub fn basis(measured_at_fair_value: bool) -> RateBasis {
    if measured_at_fair_value {
        RateBasis::AtValuationDate
    } else {
        RateBasis::Historical
    }
}

pub fn revalue_each_period() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_items_stay_at_the_historical_rate() {
        assert_eq!(basis(false), RateBasis::Historical);
        assert!(!revalue_each_period());
    }
}
