//! The economic entity: a Book reports for the boundary its scope evidence sets, with the members in it on each date.
//! Owning part of it does not let an owner's personal or other histories be merged in.

pub struct Boundary {
    pub entity: String,
    pub members: Vec<(String, String, Option<String>)>,
}

impl Boundary {
    pub fn includes(&self, book: &str, on: &str) -> bool {
        self.members.iter().any(|(member, from, until)| {
            member == book && from.as_str() <= on && until.as_deref().is_none_or(|until| on < until)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_owners_personal_book_stays_out() {
        let boundary = Boundary {
            entity: "shop".into(),
            members: vec![("book-shop".into(), "2026-01-01".into(), None)],
        };
        assert!(boundary.includes("book-shop", "2027-01-31"));
        assert!(!boundary.includes("book-owner-personal", "2027-01-31"));
    }
}
