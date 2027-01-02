//! A replacement intent: a corrected entry with its own key, linked to the original and to the exact reversal that clears
//! it. It is applied once.

pub struct Replacement<'a> {
    pub key: String,
    pub replaces: &'a str,
    pub reversal: &'a str,
}

pub fn replace<'a>(
    original: &'a str,
    reversal: Option<&'a str>,
    attempt: u32,
) -> Result<Replacement<'a>, String> {
    Ok(Replacement {
        key: format!("{original}:replacement:{attempt}"),
        replaces: original,
        reversal: reversal.ok_or("A replacement needs the reversal of the original.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_replacement_has_its_own_key() {
        let replacement = replace("je-1", Some("je-1r"), 1).unwrap();
        assert_ne!(replacement.key, replacement.replaces);
        assert!(replace("je-1", None, 1).is_err());
    }
}
