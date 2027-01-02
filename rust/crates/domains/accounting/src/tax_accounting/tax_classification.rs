//! Tax classification: binds the approved tax kind, jurisdiction and rule edition. An ambiguous or unsupported
//! classification is kept as it is, not resolved by guessing.

#[derive(Debug, PartialEq, Eq)]
pub enum Classification {
    Bound {
        kind: String,
        jurisdiction: String,
        edition: String,
    },
    Ambiguous(Vec<String>),
    Unsupported,
}

pub fn classify(candidates: &[(&str, &str, &str)]) -> Classification {
    match candidates {
        [] => Classification::Unsupported,
        [(kind, jurisdiction, edition)] => Classification::Bound {
            kind: (*kind).into(),
            jurisdiction: (*jurisdiction).into(),
            edition: (*edition).into(),
        },
        many => Classification::Ambiguous(
            many.iter()
                .map(|(kind, jurisdiction, _)| format!("{kind}@{jurisdiction}"))
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_candidates_stay_ambiguous() {
        assert!(matches!(
            classify(&[("vat", "ZW", "2026")]),
            Classification::Bound { .. }
        ));
        assert!(matches!(
            classify(&[("vat", "ZW", "2026"), ("sales", "US-NY", "2026")]),
            Classification::Ambiguous(_)
        ));
        assert_eq!(classify(&[]), Classification::Unsupported);
    }
}
