//! Who is asking, as the caller's own authentication decided it, with the request it belongs to. A read that is taken up again must
//! be taken up by the same caller; this records who, and refuses a change, but does not decide access.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CallerContext {
    pub actor: String,
    pub request: String,
    /// The edition of the caller context that was supplied.
    pub edition: u64,
}

impl CallerContext {
    pub fn new(actor: &str, request: &str, edition: u64) -> Result<Self, ServiceError> {
        if actor.trim().is_empty() {
            return Err(ServiceError::Refused(
                "a read needs the caller it is for".into(),
            ));
        }
        Ok(Self {
            actor: actor.to_owned(),
            request: request.to_owned(),
            edition,
        })
    }

    /// Taken up again by `now`: refused when another actor is asking.
    pub fn resume(&self, now: &CallerContext) -> Result<(), ServiceError> {
        if self.actor == now.actor {
            Ok(())
        } else {
            Err(ServiceError::Refused(
                "a read can only be taken up again by the caller who began it".into(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_records_with_one_actor_keep_their_requests_and_a_resume_by_another_is_refused() {
        let one = CallerContext::new("ana", "r1", 1).unwrap();
        let two = CallerContext::new("ana", "r2", 2).unwrap();
        assert_ne!(one, two);
        assert!(one.resume(&two).is_ok());
        assert!(one
            .resume(&CallerContext::new("ben", "r1", 1).unwrap())
            .is_err());
    }
}
