//! The policy registry: stable policy ids with their approved versions and where each may be used. Being in the registry is
//! not a claim that any standard is covered. Two policies sharing a name stay two records.

pub struct Entry<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub editions: &'a [u32],
}

pub fn by_name<'a>(entries: &'a [Entry<'a>], name: &str) -> Vec<&'a str> {
    entries
        .iter()
        .filter(|entry| entry.name == name)
        .map(|entry| entry.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_name_returns_distinct_records() {
        let entries = [
            Entry {
                id: "pol-1",
                name: "Revenue",
                editions: &[1, 2],
            },
            Entry {
                id: "pol-9",
                name: "Revenue",
                editions: &[1],
            },
        ];
        assert_eq!(by_name(&entries, "Revenue"), vec!["pol-1", "pol-9"]);
    }
}
