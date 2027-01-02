//! Choosing a rate: from eligible quotes by the policy's priority, with a stable tie-break. An arbitrary rate, or treating
//! two different currencies as one-for-one, is refused.

use super::Rate;

pub fn select<'a>(
    quotes: &'a [Rate],
    from: &str,
    to: &str,
    purpose: &str,
) -> Result<&'a Rate, String> {
    if from == to {
        return Err("A conversion between different currencies is needed; same-currency amounts need no rate.".into());
    }
    quotes
        .iter()
        .filter(|quote| quote.from == from && quote.to == to && quote.purpose == purpose)
        .min_by(|a, b| {
            a.priority
                .cmp(&b.priority)
                .then(a.publisher.cmp(&b.publisher))
        })
        .ok_or_else(|| format!("No eligible {from}/{to} quote for {purpose}."))
}

#[cfg(test)]
mod tests {
    use super::super::rate;
    use super::*;

    #[test]
    fn priority_then_a_stable_tie_break() {
        let quotes = vec![
            rate("initial", "2027-01-05", "1.11", 2),
            rate("initial", "2027-01-05", "1.10", 1),
        ];
        assert_eq!(
            select(&quotes, "EUR", "USD", "initial").unwrap().priority,
            1
        );
        assert!(select(&quotes, "EUR", "EUR", "initial").is_err());
        assert!(select(&quotes, "EUR", "USD", "settlement").is_err());
    }
}
