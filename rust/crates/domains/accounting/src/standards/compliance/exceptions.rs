//! Compliance exceptions: each has a reason, the exact requirements it covers, an expiry and who issued it. The findings
//! it does not cover remain, and it never spreads to other requirements by inheritance.

pub struct Exception {
    pub requirements: Vec<String>,
    pub reason: String,
    pub expires: String,
    pub issuer: String,
}

pub fn covers(exception: &Exception, requirement: &str, on: &str) -> bool {
    on < exception.expires.as_str()
        && exception
            .requirements
            .iter()
            .any(|held| held == requirement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exception_covers_only_its_requirements_until_it_expires() {
        let exception = Exception {
            requirements: vec!["r1".into()],
            reason: "system migration".into(),
            expires: "2027-03-01".into(),
            issuer: "cfo".into(),
        };
        assert!(covers(&exception, "r1", "2027-01-31"));
        assert!(!covers(&exception, "r1.a", "2027-01-31"));
        assert!(!covers(&exception, "r1", "2027-03-01"));
    }
}
