//! Cutover: the switch happens only after approved mapping, an exactly balanced position and an independent read-back
//! from the owner, all at once. A supplier balance mapped to the wrong account blocks cutover even when debits and credits
//! both total USD 500.

use vimbai_common::Money;

pub fn cutover(
    mapping_approved: bool,
    mapping_blockers: &[String],
    debits: &Money,
    credits: &Money,
    owner_readback: bool,
) -> Result<(), Vec<String>> {
    let mut reasons: Vec<String> = mapping_blockers.to_vec();
    if !mapping_approved {
        reasons.push("the mapping is not approved".into());
    }
    if debits != credits {
        reasons.push("the opening position does not balance".into());
    }
    if !owner_readback {
        reasons.push("the owner has not read the position back".into());
    }
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(reasons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_totals_do_not_override_a_wrong_mapping() {
        let five_hundred = Money::parse("500").unwrap();
        let wrong = vec!["supplier S1 is mapped to the wrong account".to_string()];
        assert!(cutover(true, &wrong, &five_hundred, &five_hundred, true).is_err());
        assert!(cutover(true, &[], &five_hundred, &five_hundred, true).is_ok());
    }
}
