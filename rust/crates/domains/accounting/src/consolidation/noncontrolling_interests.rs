//! Non-controlling interests: the approved minority share and the allocation to it, each with its ownership cut and
//! version.

use vimbai_common::Money;

pub fn allocate(result: &Money, minority_share: &Money) -> (Money, Money) {
    let minority = result.times(minority_share).round_half_up(6);
    (result.minus(&minority), minority)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_is_split_by_share() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            allocate(&money("200"), &money("0.25")),
            (money("150"), money("50"))
        );
    }
}
