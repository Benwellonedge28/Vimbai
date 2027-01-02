//! The security policy for a Book: a decision about a role in a scope, at an edition, for a period. Attachments,
//! invitations and restored rows never create authority, and a refusal says nothing about what it refused to show.

/// Where a claimed authority came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    CurrentDecision,
    Attachment,
    Invitation,
    RestoredRow,
}

/// Whether a claim gives authority: only a current decision does.
pub fn gives_authority(source: Source) -> bool {
    source == Source::CurrentDecision
}

/// What a refusal shows: the same words whatever was refused.
pub fn refusal() -> &'static str {
    "You do not have access to this."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_current_decision_gives_authority() {
        for source in [Source::Attachment, Source::Invitation, Source::RestoredRow] {
            assert!(!gives_authority(source));
        }
        assert!(gives_authority(Source::CurrentDecision));
        assert!(!refusal().contains("Book"));
    }
}
