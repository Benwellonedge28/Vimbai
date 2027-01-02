//! Where an invitation stands. Offered, delivered, accepted, activated, expired and revoked are each their own state,
//! and only activated means the person holds the role.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvitationStatus {
    Offered,
    Delivered,
    Accepted,
    Activated,
    Expired,
    Revoked,
}

impl InvitationStatus {
    pub fn holds_role(self) -> bool {
        self == InvitationStatus::Activated
    }

    /// Whether `next` may follow this status.
    pub fn may_become(self, next: InvitationStatus) -> bool {
        use InvitationStatus::*;
        matches!(
            (self, next),
            (Offered, Delivered)
                | (Delivered, Accepted)
                | (Accepted, Activated)
                | (Offered | Delivered | Accepted, Expired | Revoked)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::InvitationStatus::*;

    #[test]
    fn delivery_is_not_a_role_and_steps_are_not_skipped() {
        assert!(!Delivered.holds_role());
        assert!(!Accepted.holds_role());
        assert!(Activated.holds_role());
        assert!(!Offered.may_become(Activated));
        assert!(!Expired.may_become(Accepted));
        assert!(Accepted.may_become(Revoked));
    }
}
