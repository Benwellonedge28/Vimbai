//! A scheduled backup request: one Book, its cut-off and the policy revision that made it. Making the request does not
//! start the work.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub book: String,
    pub cutoff: String,
    pub policy_revision: u32,
    pub started: bool,
}

pub fn request(book: &str, cutoff: &str, policy_revision: u32) -> Request {
    Request {
        book: book.to_owned(),
        cutoff: cutoff.to_owned(),
        policy_revision,
        started: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_has_not_started() {
        assert!(!request("b", "2027-01-02", 3).started);
    }
}
