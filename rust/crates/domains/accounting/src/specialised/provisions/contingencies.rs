//! Contingencies: an uncertainty that is only disclosed is kept apart from a provision that qualifies for booking.
//! Missing evidence is never taken as zero.

#[derive(Debug, PartialEq, Eq)]
pub enum Treatment {
    Provision,
    DiscloseOnly,
    Unknown,
}

pub fn treat(obligation_evidence: Option<bool>, outflow_probable: Option<bool>) -> Treatment {
    match (obligation_evidence, outflow_probable) {
        (Some(true), Some(true)) => Treatment::Provision,
        (Some(_), Some(_)) => Treatment::DiscloseOnly,
        _ => Treatment::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_evidence_is_unknown() {
        assert_eq!(treat(None, Some(true)), Treatment::Unknown);
        assert_eq!(treat(Some(true), Some(false)), Treatment::DiscloseOnly);
        assert_eq!(treat(Some(true), Some(true)), Treatment::Provision);
    }
}
