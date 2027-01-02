//! What may come in through an import: the destination Book and the owner's decision are both recorded, and without
//! that decision a preview is only a preview.

pub fn may_land(destination: &str, decision_for: Option<&str>) -> bool {
    decision_for == Some(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_without_a_decision_does_not_land() {
        assert!(!may_land("b", None));
        assert!(!may_land("b", Some("c")));
        assert!(may_land("b", Some("b")));
    }
}
