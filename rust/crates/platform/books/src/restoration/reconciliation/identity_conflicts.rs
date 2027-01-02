//! A restore whose Book id, owner or type does not match the Book it is meant for is refused, and the originals and the
//! staged copy are both kept.

use crate::errors::BookError;

pub fn check(expected: (&str, &str, &str), staged: (&str, &str, &str)) -> Result<(), BookError> {
    let names = ["Book id", "owner", "type"];
    let expected = [expected.0, expected.1, expected.2];
    let staged = [staged.0, staged.1, staged.2];
    match (0..3).find(|at| expected[*at] != staged[*at]) {
        Some(at) => Err(BookError::Conflict(format!(
            "The restore's {} does not match; both are kept.",
            names[at]
        ))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swapped_owner_is_refused() {
        assert!(check(("b", "rudo", "company"), ("b", "rudo", "company")).is_ok());
        assert!(check(("b", "rudo", "company"), ("b", "tariro", "company"))
            .unwrap_err()
            .message()
            .contains("owner"));
    }
}
