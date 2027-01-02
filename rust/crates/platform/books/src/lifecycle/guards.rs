//! The revisions a lifecycle change was decided against. If the Book, its scope or its membership moved on in the
//! meantime, as after a reconnect, the change is stale and says so; it is never applied on top.

use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revisions {
    pub book: u32,
    pub scope: u32,
    pub membership: u32,
}

pub fn check(expected: Revisions, current: Revisions) -> Result<(), BookError> {
    let mut moved = Vec::new();
    if expected.book != current.book {
        moved.push("the Book");
    }
    if expected.scope != current.scope {
        moved.push("its scope");
    }
    if expected.membership != current.membership {
        moved.push("its members");
    }
    if moved.is_empty() {
        Ok(())
    } else {
        Err(BookError::Conflict(format!(
            "This change is stale: {} changed since it was prepared.",
            moved.join(" and ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_prepared_before_members_moved_is_stale() {
        let then = Revisions {
            book: 3,
            scope: 1,
            membership: 4,
        };
        assert!(check(then, then).is_ok());
        let now = Revisions {
            membership: 5,
            ..then
        };
        assert_eq!(
            check(then, now).unwrap_err().message(),
            "This change is stale: its members changed since it was prepared."
        );
    }
}
