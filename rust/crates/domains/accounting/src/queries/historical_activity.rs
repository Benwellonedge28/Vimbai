//! Historical activity: what was known as of a date and the corrections qualified later are read as different editions.

pub struct Edition<'a> {
    pub known_as_of: &'a str,
    pub id: &'a str,
}

pub fn as_known<'a>(editions: &'a [Edition<'a>], on: &str) -> Option<&'a str> {
    editions
        .iter()
        .filter(|edition| edition.known_as_of <= on)
        .max_by_key(|edition| edition.known_as_of)
        .map(|edition| edition.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_correction_is_a_later_edition() {
        let editions = [
            Edition {
                known_as_of: "2027-01-31",
                id: "e1",
            },
            Edition {
                known_as_of: "2027-02-10",
                id: "e2-corrected",
            },
        ];
        assert_eq!(as_known(&editions, "2027-02-01"), Some("e1"));
        assert_eq!(as_known(&editions, "2027-02-10"), Some("e2-corrected"));
    }
}
