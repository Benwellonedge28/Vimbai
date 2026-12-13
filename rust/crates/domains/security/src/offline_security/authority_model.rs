//! Describe the distinct authority of a local Book and a shared replica.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OfflineAuthority {
    StandaloneBook,
    SharedReplica,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OfflineEffect {
    LocalAuthoritative,
    PendingReconciliation,
}

impl OfflineAuthority {
    /// State after the local ledger or replica has durably saved the command.
    pub fn local_effect(self) -> OfflineEffect {
        match self {
            Self::StandaloneBook => OfflineEffect::LocalAuthoritative,
            Self::SharedReplica => OfflineEffect::PendingReconciliation,
        }
    }
}
