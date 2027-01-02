//! Period status: the state the owner has recorded, a request not yet verified, and a close whose result is unknown are
//! three different answers.

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Observed(String),
    Requested,
    Unknown,
}

pub fn status(owner_state: Option<&str>, requested: bool) -> Status {
    match (owner_state, requested) {
        (Some(state), _) => Status::Observed(state.into()),
        (None, true) => Status::Requested,
        (None, false) => Status::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_not_a_close() {
        assert_eq!(status(None, true), Status::Requested);
        assert_eq!(
            status(Some("closed"), true),
            Status::Observed("closed".into())
        );
    }
}
