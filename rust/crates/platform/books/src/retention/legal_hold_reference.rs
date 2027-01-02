//! A legal hold on a Book or its records, by reference to whoever placed it. While it stands nothing it covers may be
//! disposed of.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalHold {
    pub reference: String,
    pub covers: Vec<String>,
    pub released: bool,
}

pub fn holds(holds: &[LegalHold], record: &str) -> bool {
    holds.iter().any(|hold| {
        !hold.released
            && hold
                .covers
                .iter()
                .any(|covered| covered == record || covered == "*")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_standing_hold_covers_its_records() {
        let hold = LegalHold {
            reference: "court-1".into(),
            covers: vec!["r1".into()],
            released: false,
        };
        assert!(holds(std::slice::from_ref(&hold), "r1"));
        assert!(!holds(
            &[LegalHold {
                released: true,
                ..hold
            }],
            "r1"
        ));
    }
}
