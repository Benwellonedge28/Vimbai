//! Inviting someone to a Book. The invitation names the person it is for, the Book and the role offered, and whether
//! that person may hold it. Delivering it gives nobody a role.

use crate::errors::BookError;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub book: BookId,
    pub invitee: String,
    pub role: String,
    pub eligible: bool,
}

/// Whether `accepting` may accept: only the person it was made for, and only while eligible.
pub fn may_accept(invitation: &Invitation, accepting: &str) -> Result<(), BookError> {
    if invitation.invitee != accepting {
        return Err(BookError::Unauthorized(
            "This invitation was made for someone else.".into(),
        ));
    }
    if !invitation.eligible {
        return Err(BookError::Unauthorized(
            "The person invited cannot hold this role in this Book.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forwarded_invitation_cannot_be_accepted_by_another() {
        let invitation = Invitation {
            book: BookId::parse("b").unwrap(),
            invitee: "rudo".into(),
            role: "editor".into(),
            eligible: true,
        };
        assert!(may_accept(&invitation, "rudo").is_ok());
        assert!(may_accept(&invitation, "tariro").is_err());
    }
}
