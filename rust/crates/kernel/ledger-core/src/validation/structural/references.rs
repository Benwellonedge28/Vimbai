//! A reference to another record must be of the kind and Book the schema expects. One that cannot be resolved stays visibly unresolved;
//! it is never filled in.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub kind: String,
    pub id: String,
    pub scope: LedgerScope,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolved<'a> {
    Found(&'a Reference),
    Unresolved(&'a Reference),
}

pub fn check_reference<'a>(
    reference: &'a Reference,
    kind: &str,
    scope: &LedgerScope,
    exists: bool,
) -> Result<Resolved<'a>, LedgerError> {
    scope.require(&reference.scope)?;
    if reference.kind != kind {
        return Err(LedgerError::Unreadable {
            what: "a reference of the expected kind",
            said: reference.kind.clone(),
        });
    }
    Ok(if exists {
        Resolved::Found(reference)
    } else {
        Resolved::Unresolved(reference)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_reference_of_another_kind_or_book_is_refused_and_a_missing_one_stays_unresolved() {
        let invoice = Reference {
            kind: "invoice".into(),
            id: "i-1".into(),
            scope: scope("b"),
        };
        assert!(matches!(
            check_reference(&invoice, "invoice", &scope("b"), true),
            Ok(Resolved::Found(_))
        ));
        assert!(matches!(
            check_reference(&invoice, "invoice", &scope("b"), false),
            Ok(Resolved::Unresolved(_))
        ));
        assert!(check_reference(&invoice, "bill", &scope("b"), true).is_err());
        assert!(check_reference(&invoice, "invoice", &scope("c"), true).is_err());
    }
}
