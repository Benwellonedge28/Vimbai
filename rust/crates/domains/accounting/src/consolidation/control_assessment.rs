//! Control assessment: control comes from independently approved evidence. An ownership percentage alone does not
//! establish it.

use vimbai_common::Money;

pub fn controls(
    approved_control_evidence: Option<bool>,
    _ownership_share: &Money,
) -> Result<bool, String> {
    approved_control_evidence.ok_or_else(|| {
        "There is no approved control assessment; the ownership share alone does not decide.".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_majority_share_alone_is_not_control() {
        let share = Money::parse("0.6").unwrap();
        assert!(controls(None, &share).is_err());
        assert!(!controls(Some(false), &share).unwrap());
    }
}
