//! Impairment indicators: observable signs that an asset may be impaired are flagged. Flagging produces no journal and
//! assumes no amount.

pub fn flag<'a>(observations: &[(&'a str, bool)]) -> Vec<&'a str> {
    observations
        .iter()
        .filter(|(_, observed)| *observed)
        .map(|(indicator, _)| *indicator)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicators_are_flags_only() {
        assert_eq!(
            flag(&[("physical damage", true), ("market decline", false)]),
            vec!["physical damage"]
        );
    }
}
