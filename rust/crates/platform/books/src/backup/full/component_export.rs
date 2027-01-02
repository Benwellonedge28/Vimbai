//! Exporting the chosen components from one snapshot. Components not chosen are not opened.

use std::collections::BTreeMap;

pub fn export<'a>(
    snapshot: &'a BTreeMap<String, Vec<u8>>,
    chosen: &[&str],
) -> BTreeMap<&'a str, &'a [u8]> {
    snapshot
        .iter()
        .filter(|(component, _)| chosen.contains(&component.as_str()))
        .map(|(component, bytes)| (component.as_str(), bytes.as_slice()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchosen_components_stay_closed() {
        let snapshot: BTreeMap<String, Vec<u8>> = [
            ("ledger".to_string(), b"l".to_vec()),
            ("payroll".to_string(), b"p".to_vec()),
        ]
        .into();
        assert_eq!(export(&snapshot, &["ledger"]).len(), 1);
    }
}
