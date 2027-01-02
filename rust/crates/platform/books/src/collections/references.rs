//! A successor Book's reference to a predecessor's collection. The reference can name it; seeing inside it still needs
//! the predecessor's own permission.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub from_book: String,
    pub to_collection: String,
}

pub fn may_view(_reference: &Reference, permitted_in_predecessor: bool) -> bool {
    permitted_in_predecessor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_is_not_permission_to_view() {
        let reference = Reference {
            from_book: "company".into(),
            to_collection: "old-receipts".into(),
        };
        assert!(!may_view(&reference, false));
    }
}
