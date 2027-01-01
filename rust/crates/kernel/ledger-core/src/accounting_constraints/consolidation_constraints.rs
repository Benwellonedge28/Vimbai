//! A consolidation adjustment belongs to the group's own Book. It never writes into the Book of an entity in the group, whose figures
//! stay as that entity recorded them.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

pub fn check_consolidation(
    group: &LedgerScope,
    adjustment_in: &LedgerScope,
    entities: &[LedgerScope],
) -> Result<(), LedgerError> {
    if entities.contains(adjustment_in) {
        return Err(LedgerError::ScopeMismatch {
            expected: group.book.to_string(),
            found: adjustment_in.book.to_string(),
        });
    }
    group.require(adjustment_in)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn an_adjustment_goes_in_the_group_book_and_never_an_entity_book() {
        let book = |id: &str| LedgerScope::book(BookId::new(id).unwrap());
        let (group, entity) = (book("group"), book("entity-1"));
        assert!(check_consolidation(&group, &group, std::slice::from_ref(&entity)).is_ok());
        assert!(check_consolidation(&group, &entity, std::slice::from_ref(&entity)).is_err());
    }
}
