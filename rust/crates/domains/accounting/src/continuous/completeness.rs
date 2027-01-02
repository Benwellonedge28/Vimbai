//! Completeness of continuous work: which required sources and cutoff ranges are missing, reported apart from the
//! amounts in the snapshot.

pub fn missing<'a>(
    required_sources: &[&'a str],
    observed: &[(&str, &str)],
    cutoff: &str,
) -> Vec<&'a str> {
    required_sources
        .iter()
        .filter(|source| {
            !observed
                .iter()
                .any(|(held, through)| held == *source && *through >= cutoff)
        })
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_short_of_the_cutoff_is_missing() {
        let observed = [("sales", "2027-01-31"), ("payroll", "2027-01-15")];
        assert_eq!(
            missing(&["sales", "payroll", "bank"], &observed, "2027-01-31"),
            vec!["payroll", "bank"]
        );
    }
}
