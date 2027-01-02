//! Tax mappings: accounts map to tax classifications or return boxes through a versioned policy. A mapping is no evidence
//! that a return was filed.

pub struct TaxMapping {
    pub account: String,
    pub box_id: String,
    pub policy_version: u32,
}

pub fn filed(_mapping: &TaxMapping, filing_receipt: Option<&str>) -> bool {
    filing_receipt.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mapping_is_not_a_filing() {
        let mapping = TaxMapping {
            account: "acc-1".into(),
            box_id: "box 6".into(),
            policy_version: 2,
        };
        assert!(!filed(&mapping, None));
    }
}
