//! A transfer between two scopes, with the evidence that it happened. Moving money between the Book's own accounts does
//! not move it out of the business.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from_scope: String,
    pub to_scope: String,
    pub verified: bool,
}

impl Transfer {
    pub fn leaves_the_business(&self, book: &str) -> bool {
        self.from_scope.starts_with(book) && !self.to_scope.starts_with(book)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_internal_transfer_stays_inside() {
        let internal = Transfer {
            from_scope: "book-b/cash".into(),
            to_scope: "book-b/bank".into(),
            verified: true,
        };
        assert!(!internal.leaves_the_business("book-b"));
        let out = Transfer {
            to_scope: "supplier-x".into(),
            ..internal
        };
        assert!(out.leaves_the_business("book-b"));
    }
}
