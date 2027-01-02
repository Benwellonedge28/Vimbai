//! Whether hyperinflation accounting applies: from an approved framework and jurisdiction decision, never from one index
//! reading.

pub fn applies(
    decision: Option<(&str, &str)>,
    _latest_index_rise: &str,
) -> Option<(String, String)> {
    decision.map(|(jurisdiction, from)| (jurisdiction.to_owned(), from.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_high_reading_alone_does_not_switch_it_on() {
        assert_eq!(applies(None, "120%"), None);
        assert_eq!(
            applies(Some(("ZW", "2026-07-01")), "30%"),
            Some(("ZW".to_string(), "2026-07-01".to_string()))
        );
    }
}
