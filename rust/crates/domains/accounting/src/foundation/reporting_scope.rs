//! Reporting scope: the entity, the Book, the period, the presentation basis and the recorded cut are declared. What the
//! reader is allowed to see is a separate question.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub entity: String,
    pub book: String,
    pub period: String,
    pub basis: String,
    pub cut: u64,
}

pub fn declare(
    entity: &str,
    book: &str,
    period: &str,
    basis: &str,
    cut: Option<u64>,
) -> Result<Scope, String> {
    Ok(Scope {
        entity: entity.into(),
        book: book.into(),
        period: period.into(),
        basis: basis.into(),
        cut: cut.ok_or("The recorded cut is not stated.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cut_is_declared() {
        assert!(declare("co-a", "book-b", "2027-01", "accrual", None).is_err());
        assert_eq!(
            declare("co-a", "book-b", "2027-01", "accrual", Some(90))
                .unwrap()
                .cut,
            90
        );
    }
}
