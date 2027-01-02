//! Restatement: only qualifying measurements are restated, under a pinned index, with excluded items disclosed. The
//! original stays; a new index edition makes a new view and keeps the old one.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restated {
    pub original: Money,
    pub restated: Money,
    pub index_edition: String,
}

pub fn restate(
    original: &Money,
    index_then: &Money,
    index_now: &Money,
    edition: &str,
    eligible: bool,
) -> Result<Restated, String> {
    if !eligible {
        return Err(
            "This measurement is not eligible for restatement and is disclosed as excluded.".into(),
        );
    }
    Ok(Restated {
        original: original.clone(),
        restated: original.times(index_now).over(index_then).round_half_up(6),
        index_edition: edition.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_index_edition_keeps_the_original_and_the_old_view() {
        let money = |text: &str| Money::parse(text).unwrap();
        let first = restate(&money("20"), &money("100"), &money("125"), "R1", true).unwrap();
        let second = restate(&money("20"), &money("100"), &money("130"), "R2", true).unwrap();
        assert_eq!(first.restated, money("25"));
        assert_eq!(second.original, money("20"));
        assert_ne!(first, second);
        assert!(restate(&money("20"), &money("100"), &money("125"), "R1", false).is_err());
    }
}
