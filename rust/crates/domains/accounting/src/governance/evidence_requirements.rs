//! Evidence requirements: the source, fact and receipt proof each treatment needs. Missing proof is missing; it is not zero
//! and it does not mean the thing never happened.

use std::collections::BTreeMap;

pub fn missing<'a>(
    required: &BTreeMap<&str, Vec<&'a str>>,
    treatment: &str,
    held: &[&str],
) -> Vec<&'a str> {
    required.get(treatment).map_or_else(Vec::new, |needs| {
        needs
            .iter()
            .copied()
            .filter(|need| !held.contains(need))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_proof_is_named() {
        let required = BTreeMap::from([("revenue", vec!["contract", "delivery", "receipt"])]);
        assert_eq!(
            missing(&required, "revenue", &["contract"]),
            vec!["delivery", "receipt"]
        );
    }
}
