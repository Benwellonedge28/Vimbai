//! Fair value: needs a valuation basis, dated market evidence, the asset's identity and an approved selection. It is
//! never confused with the carrying amount or with the cash that was paid.

use vimbai_common::Money;

pub struct Valuation {
    pub asset: String,
    pub basis: String,
    pub market_evidence_date: Option<String>,
    pub approved: bool,
    pub value: Money,
}

pub fn fair_value(valuation: &Valuation, asset: &str) -> Result<Money, String> {
    if valuation.asset != asset {
        return Err("The valuation is for another asset.".into());
    }
    if valuation.market_evidence_date.is_none() {
        return Err("A fair value needs dated market evidence.".into());
    }
    if !valuation.approved || valuation.basis.is_empty() {
        return Err("The valuation basis has not been approved.".into());
    }
    Ok(valuation.value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fair_value_needs_dated_evidence_for_the_same_asset() {
        let valuation = Valuation {
            asset: "land-1".into(),
            basis: "market".into(),
            market_evidence_date: Some("2027-01-10".into()),
            approved: true,
            value: Money::parse("50000").unwrap(),
        };
        assert!(fair_value(&valuation, "land-1").is_ok());
        assert!(fair_value(&valuation, "land-2").is_err());
        assert!(fair_value(
            &Valuation {
                market_evidence_date: None,
                ..valuation
            },
            "land-1"
        )
        .is_err());
    }
}
