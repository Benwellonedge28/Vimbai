//! The accounting decision: posting, not posting, deferred or rejected, with the id of the policy decision that explains it.

#[derive(Debug, PartialEq, Eq)]
pub enum Disposition {
    Post,
    NoPosting,
    Deferred,
    Rejected,
}

pub struct Decision {
    pub disposition: Disposition,
    pub policy_decision: String,
}

pub fn decide(disposition: Disposition, policy_decision: Option<&str>) -> Result<Decision, String> {
    Ok(Decision {
        disposition,
        policy_decision: policy_decision
            .ok_or("A decision needs its policy decision id.")?
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_decision_is_explained() {
        assert!(decide(Disposition::Deferred, None).is_err());
        assert_eq!(
            decide(Disposition::NoPosting, Some("pd-4"))
                .unwrap()
                .disposition,
            Disposition::NoPosting
        );
    }
}
