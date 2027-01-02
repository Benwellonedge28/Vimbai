//! A container from elsewhere is untrusted until its owner's evidence says otherwise. What its own metadata claims is
//! shown as unverified, and none of its content is shown on the strength of that metadata.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    Unverified,
    Verified,
}

pub fn trust(owner_evidence: bool, _metadata_claims_verified: bool) -> Trust {
    if owner_evidence {
        Trust::Verified
    } else {
        Trust::Unverified
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_cannot_vouch_for_itself() {
        assert_eq!(trust(false, true), Trust::Unverified);
        assert_eq!(trust(true, false), Trust::Verified);
    }
}
