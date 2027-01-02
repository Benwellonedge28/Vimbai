//! Materiality: the approved policy decides disclosure and which period takes a correction. The journal's exact effect is
//! never rounded away.

use vimbai_common::Money;

pub fn material(correction: &Money, threshold: Option<&Money>) -> Result<bool, String> {
    let threshold = threshold.ok_or("There is no approved materiality threshold.")?;
    Ok(!correction.abs().minus(threshold).is_negative())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_threshold_decides_disclosure_only() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(material(&money("-40"), Some(&money("25"))).unwrap());
        assert!(!material(&money("3.17"), Some(&money("25"))).unwrap());
        assert!(material(&money("3.17"), None).is_err());
    }
}
