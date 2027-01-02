//! External chart mappings: by the external source's namespace and the mapping revision. Two accounts with the same name
//! are never merged because of it.

pub fn map<'a>(
    mappings: &'a [(&str, &str, u32, &str)],
    namespace: &str,
    external: &str,
    revision: u32,
) -> Option<&'a str> {
    mappings
        .iter()
        .find(|(held_namespace, held_external, held_revision, _)| {
            *held_namespace == namespace && *held_external == external && *held_revision == revision
        })
        .map(|(_, _, _, internal)| *internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_name_is_not_a_mapping() {
        let mappings = [("legacy-erp", "1-100", 1, "acc-cash")];
        assert_eq!(map(&mappings, "legacy-erp", "1-100", 1), Some("acc-cash"));
        assert_eq!(map(&mappings, "legacy-erp", "Cash", 1), None);
    }
}
