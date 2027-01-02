//! The requirements of the SME edition asked for, with their references. Swapping in a rule from another layer (the full
//! framework, say) is explicit and refused by default.

pub fn requirement<'a>(
    rules: &'a [(&str, &str, &str)],
    edition: &str,
    id: &str,
    allow_other_layer: bool,
) -> Result<&'a str, String> {
    if let Some((_, _, reference)) = rules
        .iter()
        .find(|(layer, held_id, _)| *layer == edition && *held_id == id)
    {
        return Ok(reference);
    }
    if allow_other_layer {
        if let Some((_, _, reference)) = rules.iter().find(|(_, held_id, _)| *held_id == id) {
            return Ok(reference);
        }
    }
    Err(format!("{id} is not in the {edition} rule set."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_layer_is_not_used_by_default() {
        let rules = [
            ("smes-2025", "inventory", "section 13"),
            ("full-2026", "leases", "ifrs 16"),
        ];
        assert_eq!(
            requirement(&rules, "smes-2025", "inventory", false).unwrap(),
            "section 13"
        );
        assert!(requirement(&rules, "smes-2025", "leases", false).is_err());
        assert!(requirement(&rules, "smes-2025", "leases", true).is_ok());
    }
}
