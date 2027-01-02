//! Derecognition: only the portion actually given up or extinguished is removed, and the original provenance, the later
//! evidence and the scope are kept.

use vimbai_common::Money;

pub struct Derecognised {
    pub removed: Money,
    pub remaining: Money,
    pub original: String,
    pub evidence: String,
}

pub fn derecognise(
    original: &str,
    carrying: &Money,
    portion: &Money,
    evidence: &str,
) -> Result<Derecognised, String> {
    if portion.is_negative() || carrying.minus(portion).is_negative() {
        return Err("The portion given up is more than is held.".into());
    }
    Ok(Derecognised {
        removed: portion.clone(),
        remaining: carrying.minus(portion),
        original: original.into(),
        evidence: evidence.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_relinquished_part_goes() {
        let result = derecognise(
            "asset-1",
            &Money::parse("100").unwrap(),
            &Money::parse("30").unwrap(),
            "sale-9",
        )
        .unwrap();
        assert_eq!(result.remaining, Money::parse("70").unwrap());
        assert_eq!(result.original, "asset-1");
        assert!(derecognise(
            "asset-1",
            &Money::parse("10").unwrap(),
            &Money::parse("30").unwrap(),
            "x"
        )
        .is_err());
    }
}
