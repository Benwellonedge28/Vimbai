//! Why a capability can or cannot be used, said precisely: a service that is down is not a feature the Book lacks, and
//! neither is a person who may not use it.

/// The answer for one capability, one Book and one person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Availability {
    Available,
    /// The owning service could not be reached; try again later.
    ServiceUnavailable(String),
    /// Not supported by its owner, or not offered to this profile.
    Unsupported(String),
    /// Supported and offered, but this person may not use it.
    Unauthorized(String),
    /// The plan does not include it.
    NotEntitled(String),
    /// The Book's type is not known, so what it offers is not known.
    Unresolved(String),
}

impl Availability {
    pub fn is_available(&self) -> bool {
        matches!(self, Availability::Available)
    }

    /// Whether trying again later could change the answer without anyone deciding anything.
    pub fn may_pass_by_itself(&self) -> bool {
        matches!(self, Availability::ServiceUnavailable(_))
    }

    pub fn code(&self) -> &'static str {
        match self {
            Availability::Available => "available",
            Availability::ServiceUnavailable(_) => "service_unavailable",
            Availability::Unsupported(_) => "unsupported",
            Availability::Unauthorized(_) => "unauthorized",
            Availability::NotEntitled(_) => "not_entitled",
            Availability::Unresolved(_) => "unresolved",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outage_reads_differently_from_a_refusal() {
        let down = Availability::ServiceUnavailable("payroll offline".into());
        let refused = Availability::Unauthorized("viewer".into());
        assert_ne!(down.code(), refused.code());
        assert!(down.may_pass_by_itself());
        assert!(!refused.may_pass_by_itself());
    }
}
