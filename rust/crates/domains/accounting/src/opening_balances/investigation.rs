//! Investigating a discrepancy: the exact source difference and its review are attached. A balancing plug is never posted
//! without an approved basis.

use vimbai_common::Money;

pub fn plug(difference: &Money, approved_basis: Option<&str>) -> Result<(Money, String), String> {
    let basis = approved_basis.ok_or("There is no approved basis for a balancing entry.")?;
    Ok((difference.clone(), basis.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_plug_without_a_basis() {
        assert!(plug(&Money::parse("3").unwrap(), None).is_err());
        assert!(plug(&Money::parse("3").unwrap(), Some("rounding policy")).is_ok());
    }
}
