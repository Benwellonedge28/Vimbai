//! Distinguish each use of a key by the caller's authority.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum KeyUse {
    /// Publication requires a key eligible to sign new revisions.
    Publish,
    /// Verification requires an independently pinned document revision.
    VerifyPinned,
}
