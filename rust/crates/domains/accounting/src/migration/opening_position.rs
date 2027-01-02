//! The opening position in a migration: when the imported history already builds up the opening position, a separate
//! opening entry would count it twice and is refused.

pub fn opening_needed(
    history_covers_opening: bool,
    opening_entry_requested: bool,
) -> Result<bool, String> {
    match (history_covers_opening, opening_entry_requested) {
        (true, true) => Err("The imported history already contains the opening position.".into()),
        (true, false) => Ok(false),
        (false, requested) => Ok(requested),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_is_not_counted_twice() {
        assert!(opening_needed(true, true).is_err());
        assert!(opening_needed(false, true).unwrap());
    }
}
