//! Contingencies: an uncertainty that qualifies is disclosed, and its possible amount stays a disclosure; it is never
//! turned into a posted provision here.

use vimbai_common::Money;

pub struct Contingency {
    pub description: String,
    pub possible_amount: Option<Money>,
}

/// The disclosure text; this function has no way to post.
pub fn disclose(contingency: &Contingency) -> String {
    match &contingency.possible_amount {
        Some(amount) => format!(
            "{}: possible outflow up to {}.",
            contingency.description,
            amount.to_every_place()
        ),
        None => format!(
            "{}: the amount cannot be estimated.",
            contingency.description
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contingency_is_disclosed_not_posted() {
        assert!(disclose(&Contingency {
            description: "Supplier claim".into(),
            possible_amount: None
        })
        .contains("cannot be estimated"));
        assert!(disclose(&Contingency {
            description: "Supplier claim".into(),
            possible_amount: Some(Money::parse("4000").unwrap())
        })
        .contains("4000"));
    }
}
