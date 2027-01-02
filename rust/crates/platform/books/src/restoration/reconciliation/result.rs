//! The result of reconciling a restore: what was chosen and whether anything was overwritten.

use serde_json::{json, Value};

use super::existing_book::{overwrites, Choice};

pub fn result(choice: Choice, confirmed: bool) -> Value {
    json!({"choice": format!("{choice:?}"), "overwrote": overwrites(choice, confirmed)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_says_whether_it_overwrote() {
        assert_eq!(
            result(Choice::OpenExisting, true)["overwrote"],
            json!(false)
        );
    }
}
