//! The states a Book can be in, and what each allows. A restored Book allows reading only: being restored says nothing
//! about who may write, sync or post.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LifecycleState {
    /// Being created; not yet ready.
    Creating,
    Active,
    /// New protected changes are held; earlier records are untouched.
    Suspended,
    /// No new operations; history and periods stay as they are.
    Closed,
    /// Sealed for keeping.
    Archived,
    /// Brought back from a copy, read-only until current checks pass.
    Restored,
    /// Someone asked for disposal; nothing has been removed.
    DisposalRequested,
    /// The lifecycle owner confirmed disposal.
    Disposed,
}

/// What a state lets a Book do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allows {
    pub read: bool,
    pub write: bool,
    pub sync: bool,
    pub post: bool,
}

impl LifecycleState {
    pub const ALL: [LifecycleState; 8] = [
        LifecycleState::Creating,
        LifecycleState::Active,
        LifecycleState::Suspended,
        LifecycleState::Closed,
        LifecycleState::Archived,
        LifecycleState::Restored,
        LifecycleState::DisposalRequested,
        LifecycleState::Disposed,
    ];

    pub fn code(self) -> &'static str {
        match self {
            LifecycleState::Creating => "creating",
            LifecycleState::Active => "active",
            LifecycleState::Suspended => "suspended",
            LifecycleState::Closed => "closed",
            LifecycleState::Archived => "archived",
            LifecycleState::Restored => "restored",
            LifecycleState::DisposalRequested => "disposal_requested",
            LifecycleState::Disposed => "disposed",
        }
    }

    pub fn allows(self) -> Allows {
        let active = self == LifecycleState::Active;
        Allows {
            read: !matches!(self, LifecycleState::Creating | LifecycleState::Disposed),
            write: active,
            sync: active,
            post: active,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_active_book_writes_syncs_or_posts() {
        for state in LifecycleState::ALL {
            let allows = state.allows();
            assert_eq!(allows.write, state == LifecycleState::Active, "{state:?}");
            assert_eq!(allows.sync, allows.write);
            assert_eq!(allows.post, allows.write);
        }
        assert!(LifecycleState::Restored.allows().read);
        assert!(LifecycleState::DisposalRequested.allows().read);
    }
}
