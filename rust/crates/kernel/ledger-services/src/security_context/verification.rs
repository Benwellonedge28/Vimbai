//! Checking a caller's scope against what a request touches, and saying what did not fit. It grants nothing.

use crate::security_context::authorised_scope::AuthorisedScope;

pub fn outside(scope: &AuthorisedScope, books: &[&str]) -> Vec<String> {
    books
        .iter()
        .filter(|book| !scope.books.iter().any(|held| held == *book))
        .map(|book| (*book).to_owned())
        .collect()
}
