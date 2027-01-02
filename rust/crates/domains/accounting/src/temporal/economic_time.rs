//! Economic time: the date that matters economically, from the owner, is kept apart from when a bank feed delivered it and
//! when Accounting decided on it.

pub struct Times<'a> {
    pub economic: Option<&'a str>,
    pub feed_arrival: &'a str,
    pub decided: &'a str,
}

pub fn economic<'a>(times: &Times<'a>) -> Option<&'a str> {
    times.economic
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_arrival_is_not_economic_time() {
        let times = Times {
            economic: None,
            feed_arrival: "2027-01-03",
            decided: "2027-01-04",
        };
        assert_eq!(economic(&times), None);
    }
}
