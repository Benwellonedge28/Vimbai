//! The members a person sees for a Book: the ones Tenancy qualified, with their status, for that Book only. Asking by
//! another filter never brings back members of other Books.

use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub book: String,
    pub user: String,
    pub role: String,
    pub status: String,
    pub qualified: bool,
}

pub fn view(members: &[Member], book: &str) -> Vec<Value> {
    members
        .iter()
        .filter(|member| member.book == book && member.qualified)
        .map(|member| json!({"user": member.user, "role": member.role, "status": member.status}))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_books_members_never_show() {
        let member = |book: &str, user: &str, qualified| Member {
            book: book.into(),
            user: user.into(),
            role: "editor".into(),
            status: "active".into(),
            qualified,
        };
        let all = [
            member("a", "rudo", true),
            member("b", "tariro", true),
            member("a", "ghost", false),
        ];
        assert_eq!(
            view(&all, "a"),
            [json!({"user": "rudo", "role": "editor", "status": "active"})]
        );
    }
}
