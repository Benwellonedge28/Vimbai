//! Closing intents: the closing effect's identity comes from the fiscal period and the Book, so it can be submitted only
//! once; a changed submission under the same identity is refused.

use std::collections::BTreeMap;

pub fn identity(book: &str, fiscal_year: &str) -> String {
    format!("close:{book}:{fiscal_year}")
}

pub fn submit(
    submitted: &mut BTreeMap<String, String>,
    book: &str,
    fiscal_year: &str,
    content_digest: &str,
) -> Result<bool, String> {
    let id = identity(book, fiscal_year);
    match submitted.get(&id) {
        Some(held) if held == content_digest => Ok(false),
        Some(_) => Err(format!(
            "{id} was already submitted with different content."
        )),
        None => {
            submitted.insert(id, content_digest.to_owned());
            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_closed_once() {
        let mut submitted = BTreeMap::new();
        assert!(submit(&mut submitted, "book-b", "FY2027", "d1").unwrap());
        assert!(!submit(&mut submitted, "book-b", "FY2027", "d1").unwrap());
        assert!(submit(&mut submitted, "book-b", "FY2027", "d2").is_err());
    }
}
