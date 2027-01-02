//! Current cost: the cost today of replacing like with like, at a stated date. A quote for a different specification or
//! unit is refused, and a list price alone is not decisive.

use vimbai_common::Money;

pub struct Quote {
    pub specification: String,
    pub unit: String,
    pub price: Money,
    pub list_price_only: bool,
}

pub fn current_cost(
    asset_specification: &str,
    asset_unit: &str,
    quote: &Quote,
) -> Result<Money, String> {
    if quote.specification != asset_specification || quote.unit != asset_unit {
        return Err("The quote is not for a like-for-like replacement.".into());
    }
    if quote.list_price_only {
        return Err("A list price alone does not settle the current cost.".into());
    }
    Ok(quote.price.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mismatched_quote_is_refused() {
        let quote = Quote {
            specification: "press-500".into(),
            unit: "each".into(),
            price: Money::parse("9000").unwrap(),
            list_price_only: false,
        };
        assert!(current_cost("press-500", "each", &quote).is_ok());
        assert!(current_cost("press-700", "each", &quote).is_err());
        assert!(current_cost(
            "press-500",
            "each",
            &Quote {
                list_price_only: true,
                ..quote
            }
        )
        .is_err());
    }
}
