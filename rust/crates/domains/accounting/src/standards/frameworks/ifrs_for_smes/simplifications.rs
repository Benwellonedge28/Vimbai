//! SME simplifications, per edition and applicability. A simplification never carries over into the full framework or a
//! purpose it does not support.

pub fn allowed(simplifications: &[(&str, &str)], framework: &str, simplification: &str) -> bool {
    framework.starts_with("smes")
        && simplifications
            .iter()
            .any(|(edition, name)| *edition == framework && *name == simplification)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_simplification_stays_in_its_edition() {
        let simplifications = [("smes-2025", "cost model for investment property")];
        assert!(allowed(
            &simplifications,
            "smes-2025",
            "cost model for investment property"
        ));
        assert!(!allowed(
            &simplifications,
            "full-2026",
            "cost model for investment property"
        ));
    }
}
