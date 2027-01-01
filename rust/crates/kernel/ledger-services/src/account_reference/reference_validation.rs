//! A reference is checked before any source is asked to read it: it names an account number, in the caller's Book, of a chart
//! edition the caller has.

use crate::foundation::{ServiceError, ServiceScope};

pub fn check(
    scope: &ServiceScope,
    book: &str,
    number: &str,
    chart_edition: Option<u64>,
    held: u64,
) -> Result<(), ServiceError> {
    if scope.book.as_str() != book {
        return Err(ServiceError::OutOfScope);
    }
    if number.trim().is_empty() || number.trim() != number {
        return Err(ServiceError::InvalidReference(number.to_owned()));
    }
    if let Some(asked) = chart_edition {
        if asked > held {
            return Err(ServiceError::UnknownVersion(format!(
                "chart edition {asked}"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_book_a_blank_number_and_a_future_edition_are_refused_before_reading() {
        let scope = ServiceScope::book("u", "b").unwrap();
        assert_eq!(
            check(&scope, "other", "1000", None, 1),
            Err(ServiceError::OutOfScope)
        );
        assert!(check(&scope, "b", " 1000", None, 1).is_err());
        assert!(check(&scope, "b", "1000", Some(9), 1).is_err());
        assert!(check(&scope, "b", "1000", Some(1), 1).is_ok());
    }
}
