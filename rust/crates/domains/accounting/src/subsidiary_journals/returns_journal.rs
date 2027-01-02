//! The subsidiary returns journal: an accepted return tied to its original source, with separate stock, money and
//! adjustment effects. A return with stock observed and no money receipt shows the money as unknown.

#[derive(Debug, PartialEq, Eq)]
pub struct ReturnEffects {
    pub original: String,
    pub stock: Option<bool>,
    pub money: Option<bool>,
    pub adjustment: Option<String>,
}

pub fn money_state(effects: &ReturnEffects) -> &'static str {
    match effects.money {
        Some(true) => "refunded",
        Some(false) => "not refunded",
        None => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_back_does_not_mean_money_back() {
        let effects = ReturnEffects {
            original: "inv-4".into(),
            stock: Some(true),
            money: None,
            adjustment: None,
        };
        assert_eq!(money_state(&effects), "unknown");
    }
}
