//! Effective intervals: declared half-open intervals with the time zone and calendar stated. A boundary is read in that
//! time zone, not the server's.

pub struct Interval<'a> {
    pub from: &'a str,
    pub until: &'a str,
    pub time_zone: &'a str,
}

pub fn contains(interval: &Interval, local_date: &str, time_zone: &str) -> Result<bool, String> {
    if interval.time_zone != time_zone {
        return Err(format!(
            "The date is in {time_zone}, but the interval is in {}.",
            interval.time_zone
        ));
    }
    Ok(interval.from <= local_date && local_date < interval.until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_in_another_zone_are_refused() {
        let january = Interval {
            from: "2027-01-01",
            until: "2027-02-01",
            time_zone: "Africa/Harare",
        };
        assert!(contains(&january, "2027-01-31", "Africa/Harare").unwrap());
        assert!(!contains(&january, "2027-02-01", "Africa/Harare").unwrap());
        assert!(contains(&january, "2027-01-31", "UTC").is_err());
    }
}
