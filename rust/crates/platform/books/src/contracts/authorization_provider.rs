//! Asking Security whether someone may act on a Book now. An archived role, or verified history of one, is never
//! current authority: a restored Book stays read-only until Security says otherwise today.

use super::Outcome;
use crate::foundation::identity::BookId;
use crate::foundation::state::OperationState;

/// Security's current answer about one person and one Book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission {
    pub book: BookId,
    pub user: String,
    pub may_write: bool,
    /// True only when Security evaluated it now, not when it was read from an archive or a backup.
    pub current: bool,
}

pub trait AuthorizationProvider {
    fn permission(&self, book: &BookId, user: &str) -> Outcome<Permission>;
}

/// The state a Book activated or restored for `user` may take: writable only on a current, qualified yes from Security.
pub fn state_on_activation<P: AuthorizationProvider + ?Sized>(
    provider: &P,
    book: &BookId,
    user: &str,
) -> OperationState {
    match provider.permission(book, user).qualified() {
        Some(permission)
            if permission.current
                && permission.may_write
                && &permission.book == book
                && permission.user == user =>
        {
            OperationState::Active
        }
        _ => OperationState::ReadOnly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Answer(Outcome<Permission>);
    impl AuthorizationProvider for Answer {
        fn permission(&self, _: &BookId, _: &str) -> Outcome<Permission> {
            self.0.clone()
        }
    }

    #[test]
    fn an_archived_role_leaves_a_restored_book_read_only() {
        let book = BookId::parse("b").unwrap();
        let yes = |current| {
            Answer(Outcome::Qualified(Permission {
                book: book.clone(),
                user: "u".into(),
                may_write: true,
                current,
            }))
        };
        assert_eq!(
            state_on_activation(&yes(true), &book, "u"),
            OperationState::Active
        );
        assert_eq!(
            state_on_activation(&yes(false), &book, "u"),
            OperationState::ReadOnly
        );
        let down = Answer(Outcome::Unavailable("offline".into()));
        assert_eq!(
            state_on_activation(&down, &book, "u"),
            OperationState::ReadOnly
        );
    }
}
