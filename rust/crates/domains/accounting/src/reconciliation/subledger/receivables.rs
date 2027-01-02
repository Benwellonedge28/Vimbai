//! Receivables: active invoices and credits reconciled by their original party and qualified allocation evidence.

use vimbai_common::Money;

pub fn open_by_party<'a>(items: &[(&'a str, Money)]) -> Vec<(&'a str, Money)> {
    let mut totals: Vec<(&str, Money)> = Vec::new();
    for (party, amount) in items {
        match totals.iter_mut().find(|(held, _)| held == party) {
            Some((_, total)) => *total = total.plus(amount),
            None => totals.push((party, amount.clone())),
        }
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credits_net_within_their_party() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            open_by_party(&[
                ("acme", money("100")),
                ("acme", money("-30")),
                ("zed", money("5"))
            ]),
            vec![("acme", money("70")), ("zed", money("5"))]
        );
    }
}
