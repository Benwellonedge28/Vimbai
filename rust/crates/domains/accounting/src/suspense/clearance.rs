//! Clearing suspense: only the approved, linked amount moves to the account it resolved to. Any disputed remainder stays in
//! suspense, and one observed clearance is never counted twice.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub fn clear(
    seen: &mut BTreeSet<String>,
    open: &Money,
    clearance: &str,
    amount: &Money,
    approved: bool,
) -> Result<Money, String> {
    if !approved {
        return Err("The clearance is not approved.".into());
    }
    if open.minus(amount).is_negative() {
        return Err("The clearance is more than is open.".into());
    }
    if !seen.insert(clearance.to_owned()) {
        return Err(format!("{clearance} has already been applied."));
    }
    Ok(open.minus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_clearance_applies_once() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut seen = BTreeSet::new();
        assert_eq!(
            clear(&mut seen, &money("50"), "cl-1", &money("20"), true).unwrap(),
            money("30")
        );
        assert!(clear(&mut seen, &money("30"), "cl-1", &money("20"), true).is_err());
    }
}
