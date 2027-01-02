//! Query filters: typed and normalised, with an empty or unknown scope stated. Today's date is never filled in silently.

#[derive(Debug, PartialEq, Eq)]
pub struct Filter {
    pub scope: Scope,
    pub as_of: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Scope {
    Books(Vec<String>),
    Empty,
}

pub fn normalise(books: &[&str], as_of: Option<&str>) -> Result<Filter, String> {
    let as_of = as_of.ok_or("The query must say as of when.")?;
    let mut books: Vec<String> = books
        .iter()
        .map(|book| book.trim().to_owned())
        .filter(|book| !book.is_empty())
        .collect();
    books.sort();
    books.dedup();
    Ok(Filter {
        scope: if books.is_empty() {
            Scope::Empty
        } else {
            Scope::Books(books)
        },
        as_of: as_of.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_date_is_not_today() {
        assert!(normalise(&["b"], None).is_err());
        assert_eq!(
            normalise(&[" ", ""], Some("2027-01-31")).unwrap().scope,
            Scope::Empty
        );
        assert_eq!(
            normalise(&["b", "a", "b"], Some("2027-01-31"))
                .unwrap()
                .scope,
            Scope::Books(vec!["a".into(), "b".into()])
        );
    }
}
