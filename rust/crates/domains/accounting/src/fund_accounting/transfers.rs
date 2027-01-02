//! Transfers between funds: the approved source and destination funds and amounts are distinct scopes, and the effects must
//! line up exactly. A missing receiving entry is reported, never created.

use vimbai_common::Money;

pub fn aligned(sent: Option<&Money>, received: Option<&Money>) -> Result<(), String> {
    match (sent, received) {
        (Some(sent), Some(received)) if sent == received => Ok(()),
        (Some(_), Some(_)) => Err("The two sides of the transfer differ.".into()),
        (Some(_), None) => Err("The receiving fund has no matching entry.".into()),
        (None, _) => Err("The sending fund has no entry.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_side_is_reported_not_made() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(aligned(Some(&money("50")), None).is_err());
        assert!(aligned(Some(&money("50")), Some(&money("50"))).is_ok());
    }
}
