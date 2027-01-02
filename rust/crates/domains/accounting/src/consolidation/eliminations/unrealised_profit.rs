//! Unrealised intra-group profit: removed on the share of goods still held in the group, from approved provenance. If how
//! much has been sold on is unknown, the figure stays unqualified.

use vimbai_common::Money;

pub fn unrealised(margin: &Money, still_held_share: Option<&Money>) -> Result<Money, String> {
    still_held_share
        .map(|share| margin.times(share))
        .ok_or_else(|| "How much is still held is not known.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_sell_through_stays_unqualified() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            unrealised(&money("40"), Some(&money("0.5"))).unwrap(),
            money("20")
        );
        assert!(unrealised(&money("40"), None).is_err());
    }
}
