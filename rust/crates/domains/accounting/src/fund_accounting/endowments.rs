//! Endowments: the source restrictions and the allowed basis for releasing income are kept apart from what the investments
//! are worth.

use vimbai_common::Money;

pub fn releasable(
    corpus: &Money,
    current_value: &Money,
    release_rate: Option<&Money>,
    may_spend_corpus: bool,
) -> Result<Money, String> {
    let rate = release_rate.ok_or("There is no allowed release basis.")?;
    let release = current_value.times(rate).round_half_up(2);
    if may_spend_corpus {
        return Ok(release);
    }
    let above_corpus = current_value.minus(corpus).max_zero();
    Ok(if release.minus(&above_corpus).is_negative() {
        release
    } else {
        above_corpus
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corpus_is_protected() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            releasable(&money("1000"), &money("1100"), Some(&money("0.04")), false).unwrap(),
            money("44")
        );
        assert_eq!(
            releasable(&money("1000"), &money("1020"), Some(&money("0.04")), false).unwrap(),
            money("20")
        );
        assert_eq!(
            releasable(&money("1000"), &money("900"), Some(&money("0.04")), false).unwrap(),
            Money::zero()
        );
        assert!(releasable(&money("1000"), &money("1100"), None, false).is_err());
    }
}
