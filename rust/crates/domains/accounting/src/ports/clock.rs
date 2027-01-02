//! The clock port: business and recorded times are passed in, so a policy can be evaluated again with the same result.
//! There is no hidden "now".

pub trait Clock {
    fn business_time(&self) -> String;
    fn recorded_time(&self) -> String;
}

pub struct Fixed {
    pub business: String,
    pub recorded: String,
}

impl Clock for Fixed {
    fn business_time(&self) -> String {
        self.business.clone()
    }
    fn recorded_time(&self) -> String {
        self.recorded.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_come_from_the_caller() {
        let clock = Fixed {
            business: "2027-02-28".into(),
            recorded: "2027-03-05T10:00:00Z".into(),
        };
        assert_eq!(clock.business_time(), "2027-02-28");
    }
}
