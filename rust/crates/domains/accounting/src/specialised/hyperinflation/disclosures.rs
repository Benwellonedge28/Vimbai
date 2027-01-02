//! Hyperinflation disclosures: why it applies, which index edition, and the limits on comparability, all from the same
//! restatement cut.

pub fn disclose(
    basis: &str,
    index_edition: &str,
    cut: &str,
    comparability_note: Option<&str>,
) -> String {
    let mut text = format!("Restated under {basis} using index {index_edition} at {cut}.");
    if let Some(note) = comparability_note {
        text.push(' ');
        text.push_str(note);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disclosure_names_the_index_and_cut() {
        let text = disclose(
            "the 2026 decision",
            "cpi-v3",
            "2027-01-31",
            Some("Prior year figures are not comparable."),
        );
        assert!(
            text.contains("cpi-v3")
                && text.contains("2027-01-31")
                && text.contains("not comparable")
        );
    }
}
