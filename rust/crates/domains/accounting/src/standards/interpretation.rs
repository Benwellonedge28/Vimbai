//! Interpretations: each records its authority, a reference to its text, its revision and the rules it applies to. A
//! local note cannot override a mandatory requirement in force.

pub struct Interpretation {
    pub authority: String,
    pub reference: String,
    pub revision: u32,
    pub rules: Vec<String>,
    pub is_local_note: bool,
}

pub fn may_override(interpretation: &Interpretation, rule_is_mandatory: bool) -> bool {
    !(interpretation.is_local_note && rule_is_mandatory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_note_cannot_override_a_mandatory_rule() {
        let note = Interpretation {
            authority: "finance team".into(),
            reference: "memo-3".into(),
            revision: 1,
            rules: vec!["req-1".into()],
            is_local_note: true,
        };
        assert!(!may_override(&note, true));
        assert!(may_override(&note, false));
    }
}
