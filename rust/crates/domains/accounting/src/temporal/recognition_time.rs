//! Recognition time: the date the policy selects for recognition is kept apart from when the entry was submitted and when
//! the journal was durably committed.

pub struct Times<'a> {
    pub recognised: &'a str,
    pub submitted: &'a str,
    pub committed: Option<&'a str>,
}

pub fn period_date<'a>(times: &Times<'a>) -> &'a str {
    times.recognised
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_period_follows_recognition() {
        let times = Times {
            recognised: "2027-01-31",
            submitted: "2027-02-02",
            committed: Some("2027-02-02"),
        };
        assert_eq!(period_date(&times), "2027-01-31");
    }
}
