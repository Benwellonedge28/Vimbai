//! Translating a foreign operation: each reporting element uses its approved rate class (closing for balances, average or
//! actual for results, historical for equity). The translation lives outside the operation's own ledger.

#[derive(Debug, PartialEq, Eq)]
pub enum RateClass {
    Closing,
    Average,
    Historical,
}

pub fn rate_class(element: &str) -> Option<RateClass> {
    match element {
        "asset" | "liability" => Some(RateClass::Closing),
        "income" | "expense" => Some(RateClass::Average),
        "equity" => Some(RateClass::Historical),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_element_has_its_rate_class() {
        assert_eq!(rate_class("asset"), Some(RateClass::Closing));
        assert_eq!(rate_class("equity"), Some(RateClass::Historical));
        assert_eq!(rate_class("other"), None);
    }
}
