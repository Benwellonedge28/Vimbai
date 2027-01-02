//! Specific identification: needs the item or lot identity and its cost evidence. Without them the method does not quietly
//! fall back to another.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn cost<'a>(lots: &'a BTreeMap<&str, Money>, lot: Option<&str>) -> Result<&'a Money, String> {
    let lot = lot.ok_or("The item's lot is not identified.")?;
    lots.get(lot)
        .ok_or_else(|| format!("There is no cost evidence for {lot}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_lot_does_not_fall_back() {
        let lots = BTreeMap::from([("lot-7", Money::parse("250").unwrap())]);
        assert!(cost(&lots, None).is_err());
        assert!(cost(&lots, Some("lot-8")).is_err());
        assert_eq!(
            cost(&lots, Some("lot-7")).unwrap(),
            &Money::parse("250").unwrap()
        );
    }
}
