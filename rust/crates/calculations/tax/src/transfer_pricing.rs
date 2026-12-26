//! tax-service `/transfer-pricing`: comparable-uncontrolled-price test.

use serde::Serialize;
use std::collections::BTreeMap;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::hundredths;

#[derive(Debug, Clone, Serialize)]
pub struct TransferPricingResult {
    pub company_id: String,
    #[serde(serialize_with = "two_places")]
    pub arm_length_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub adjustment_required: Money,
    pub method_used: String,
    #[serde(serialize_with = "two_places")]
    pub range_low: Money,
    #[serde(serialize_with = "two_places")]
    pub range_high: Money,
    pub compliance_status: String,
}

/// `comparables` may be empty: the service divides by `max(len, 1)` and
/// falls back to the transaction amount when no "price" keys are present.
pub fn transfer_pricing(
    company_id: &str,
    transaction_amount: &Money,
    comparables: &[BTreeMap<String, Money>],
) -> TransferPricingResult {
    let comparable_avg = if comparables.is_empty() {
        transaction_amount.clone()
    } else {
        let prices = comparables
            .iter()
            .map(|c| c.get("price").unwrap_or(transaction_amount));
        Money::sum(prices).over(&Money::from_u64(comparables.len() as u64))
    };

    let adjustment = transaction_amount.minus(&comparable_avg);
    let status = if adjustment.abs() < comparable_avg.times(&hundredths(5)) {
        "compliant"
    } else {
        "review_required"
    };

    TransferPricingResult {
        company_id: company_id.to_string(),
        arm_length_amount: comparable_avg.round(2),
        adjustment_required: adjustment.round(2),
        method_used: "Comparable Uncontrolled Price".to_string(),
        range_low: comparable_avg.times(&hundredths(90)).round(2),
        range_high: comparable_avg.times(&hundredths(110)).round(2),
        compliance_status: status.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn comp(price: Money) -> BTreeMap<String, Money> {
        let mut m = BTreeMap::new();
        m.insert("price".to_string(), price);
        m
    }

    #[test]
    fn within_five_percent_is_compliant() {
        let r = transfer_pricing("c1", &m("102000"), &[comp(m("100000")), comp(m("100000"))]);
        assert_eq!(r.arm_length_amount, m("100000"));
        assert_eq!(r.adjustment_required, m("2000"));
        assert_eq!(r.compliance_status, "compliant");
        assert_eq!(r.range_low, m("90000"));
        assert_eq!(r.range_high, m("110000"));
    }

    #[test]
    fn large_adjustment_requires_review() {
        let r = transfer_pricing("c1", &m("150000"), &[comp(m("100000"))]);
        assert_eq!(r.adjustment_required, m("50000"));
        assert_eq!(r.compliance_status, "review_required");
    }

    #[test]
    fn missing_price_key_falls_back_to_transaction() {
        let r = transfer_pricing("c1", &m("120000"), &[BTreeMap::new()]);
        assert_eq!(r.arm_length_amount, m("120000"));
        assert_eq!(r.adjustment_required, m("0"));
        assert_eq!(r.compliance_status, "compliant");
    }
}
