//! Foreign operations: translated with the approved functional and presentation currencies, with translation differences
//! tracked apart from results.

use vimbai_common::Money;

pub struct Translated {
    pub assets_net: Money,
    pub result: Money,
    pub translation_difference: Money,
}

/// Net assets at the closing rate, the result at the average rate, and the difference kept separately.
pub fn translate(
    opening_net: &Money,
    result: &Money,
    opening_rate: &Money,
    average_rate: &Money,
    closing_rate: &Money,
) -> Translated {
    let closing_net = opening_net.plus(result).times(closing_rate);
    let opening_translated = opening_net.times(opening_rate);
    let result_translated = result.times(average_rate);
    Translated {
        translation_difference: closing_net
            .minus(&opening_translated)
            .minus(&result_translated),
        assets_net: closing_net,
        result: result_translated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_translation_difference_is_kept_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let translated = translate(
            &money("100"),
            &money("20"),
            &money("1"),
            &money("1.1"),
            &money("1.2"),
        );
        assert_eq!(translated.assets_net, money("144"));
        assert_eq!(translated.result, money("22"));
        assert_eq!(translated.translation_difference, money("22"));
    }
}
