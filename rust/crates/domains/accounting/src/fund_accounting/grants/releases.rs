//! Releasing a grant: only the eligible portion is recognised, and the restricted remainder stays under the original grant
//! id.

use vimbai_common::Money;

pub fn release(grant: &str, restricted: &Money, eligible: &Money) -> (Money, (String, Money)) {
    let released = if eligible.minus(restricted).is_negative() {
        eligible.clone()
    } else {
        restricted.clone()
    };
    let left = restricted.minus(&released);
    (released, (grant.to_owned(), left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_remainder_keeps_its_grant_id() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            release("g-1", &money("300"), &money("100")),
            (money("100"), ("g-1".to_string(), money("200")))
        );
    }
}
