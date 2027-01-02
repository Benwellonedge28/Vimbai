//! An adjustment intent: an exact linked difference with an approved reason and its source. The original is never written.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct AdjustmentIntent {
    pub original: String,
    pub delta: Money,
    pub reason: String,
}

pub fn adjust(
    original: &str,
    delta: &Money,
    reason: Option<&str>,
) -> Result<AdjustmentIntent, String> {
    if delta.is_zero() {
        return Err("A correction of zero changes nothing.".into());
    }
    Ok(AdjustmentIntent {
        original: original.into(),
        delta: delta.clone(),
        reason: reason
            .ok_or("A correction needs its approved reason.")?
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_is_a_linked_delta() {
        assert_eq!(
            adjust("inv-1", &Money::parse("-40").unwrap(), Some("price error"))
                .unwrap()
                .original,
            "inv-1"
        );
        assert!(adjust("inv-1", &Money::zero(), Some("x")).is_err());
    }
}
