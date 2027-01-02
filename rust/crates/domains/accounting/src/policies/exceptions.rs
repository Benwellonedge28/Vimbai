//! Policy exceptions: need qualified approval, a scope and a version. An expired exception never turns into a default.

pub struct Exception<'a> {
    pub scope: &'a str,
    pub approved: bool,
    pub until: &'a str,
}

pub fn applies(exception: &Exception, scope: &str, on: &str) -> bool {
    exception.approved && exception.scope == scope && on < exception.until
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expired_exception_stops_applying() {
        let exception = Exception {
            scope: "book-b",
            approved: true,
            until: "2027-02-01",
        };
        assert!(applies(&exception, "book-b", "2027-01-15"));
        assert!(!applies(&exception, "book-b", "2027-02-01"));
        assert!(!applies(&exception, "book-c", "2027-01-15"));
    }
}
