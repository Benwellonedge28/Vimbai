//! Rate supersession: a replacement rate is added and the calculations that used the old one are marked stale. Journals
//! already posted are not rewritten.

use super::Rate;

pub fn supersede(
    history: &mut Vec<Rate>,
    replacement: Rate,
    used_by: &[(&str, u32)],
) -> Vec<String> {
    let old_revision = replacement.revision.saturating_sub(1);
    history.push(replacement);
    used_by
        .iter()
        .filter(|(_, revision)| *revision == old_revision)
        .map(|(calculation, _)| (*calculation).to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::rate;
    use super::*;

    #[test]
    fn the_old_rate_stays_and_dependants_go_stale() {
        let mut history = vec![rate("initial", "2027-01-05", "1.10", 1)];
        let replacement = super::super::Rate {
            revision: 2,
            ..rate("initial", "2027-01-05", "1.12", 1)
        };
        let stale = supersede(
            &mut history,
            replacement,
            &[("reval-jan", 1), ("reval-feb", 2)],
        );
        assert_eq!(history.len(), 2);
        assert_eq!(stale, vec!["reval-jan".to_string()]);
    }
}
