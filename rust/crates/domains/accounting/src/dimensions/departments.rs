//! Departments: resolved through the organisation's authority, with history kept across renames and splits. An entry that
//! referenced department D1 at edition 4 still reads edition 4 after a rename at edition 5.

pub struct Edition<'a> {
    pub department: &'a str,
    pub edition: u32,
    pub name: &'a str,
}

pub fn name_at<'a>(editions: &[Edition<'a>], department: &str, edition: u32) -> Option<&'a str> {
    editions
        .iter()
        .find(|held| held.department == department && held.edition == edition)
        .map(|held| held.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_keeps_the_edition_it_referenced() {
        let editions = [
            Edition {
                department: "D1",
                edition: 4,
                name: "Sales",
            },
            Edition {
                department: "D1",
                edition: 5,
                name: "Revenue Team",
            },
        ];
        assert_eq!(name_at(&editions, "D1", 4), Some("Sales"));
    }
}
