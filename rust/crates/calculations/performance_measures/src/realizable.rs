//! Net realisable value, scrap value and straight-line residual value.
//!
//! Every figure here is a subtraction of amounts: what a thing will fetch, less
//! what it costs to finish it and sell it, or proceeds less the cost of disposal.
//! Those are decimals so that a valuation does not inherit a double's drift, and
//! so that a write-down to NRV is the exact shortfall of cost below it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use vimbai_common::money::{every_place, two_places};
use vimbai_common::Money;

/// An amount in a payload, given as a number or as text. One that cannot be read is an error.
pub(crate) fn amount_in(payload: &Value, key: &str) -> Result<Money, String> {
    let given = match payload.get(key) {
        None | Some(Value::Null) => return Ok(Money::zero()),
        Some(Value::String(text)) if text.trim().is_empty() => return Ok(Money::zero()),
        Some(Value::String(text)) => text.trim().to_string(),
        Some(other) => other.to_string(),
    };
    Money::parse(&given).map_err(|_| format!("{key} is not an amount that can be read"))
}

/// A whole number in a payload, such as a count, given as a number or as text. None is zero; a fraction is an error.
pub(crate) fn whole_in(payload: &Value, key: &str) -> Result<i64, String> {
    let amount = amount_in(payload, key)?;
    let text = amount.to_every_place();
    let whole = text
        .strip_suffix(".00")
        .and_then(|digits| digits.parse().ok());
    whole.ok_or_else(|| format!("{key} is not a whole number"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NrvResult {
    #[serde(serialize_with = "every_place")]
    pub selling_price: Money,
    #[serde(serialize_with = "every_place")]
    pub completion_cost: Money,
    #[serde(serialize_with = "every_place")]
    pub selling_cost: Money,
    #[serde(serialize_with = "every_place")]
    pub net_realizable_value: Money,
    pub formula: String,
}

/// NRV = selling price less completion and selling costs.
pub fn net_realizable_value(
    selling_price: Money,
    completion_cost: Money,
    selling_cost: Money,
) -> NrvResult {
    let nrv = selling_price.minus(&completion_cost).minus(&selling_cost);
    NrvResult {
        formula: format!(
            "{} - {} - {} = {}",
            selling_price.to_every_place(),
            completion_cost.to_every_place(),
            selling_cost.to_every_place(),
            nrv.to_every_place()
        ),
        selling_price,
        completion_cost,
        selling_cost,
        net_realizable_value: nrv,
    }
}

/// `/calculate-nrv`, accepting the two capitalised spellings the service used.
pub fn net_realizable_value_from_json(payload: &Value) -> Result<Value, String> {
    let pick = |lower: &str, upper: &str| {
        if payload.get(lower).is_some() {
            amount_in(payload, lower)
        } else {
            amount_in(payload, upper)
        }
    };
    let result = net_realizable_value(
        pick("selling_price", "selling_Price")?,
        pick("completion_cost", "Completion_Cost")?,
        amount_in(payload, "selling_cost")?,
    );
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScrapValueResult {
    #[serde(serialize_with = "two_places")]
    pub original_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub accumulated_depreciation: Money,
    #[serde(serialize_with = "two_places")]
    pub net_book_value: Money,
    #[serde(serialize_with = "two_places")]
    pub disposal_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub proceeds_from_sale: Money,
    #[serde(serialize_with = "two_places")]
    pub scrap_value: Money,
    #[serde(serialize_with = "two_places")]
    pub gain_loss_on_disposal: Money,
}

/// Scrap value.
///
/// Preserved quirk: without proceeds there is no scrap value at all, so an asset
/// scrapped at a loss against a disposal cost reports zero rather than the cost.
pub fn scrap_value(
    original_cost: Money,
    accumulated_depreciation: Money,
    disposal_cost: Money,
    proceeds_from_sale: Money,
) -> ScrapValueResult {
    let net_book_value = original_cost.minus(&accumulated_depreciation);
    let scrap = if proceeds_from_sale > Money::zero() {
        proceeds_from_sale.minus(&disposal_cost)
    } else {
        Money::zero()
    };
    ScrapValueResult {
        gain_loss_on_disposal: scrap.minus(&net_book_value),
        original_cost,
        accumulated_depreciation,
        net_book_value,
        disposal_cost,
        proceeds_from_sale,
        scrap_value: scrap,
    }
}

/// `/scrap-value`.
pub fn scrap_value_from_json(payload: &Value) -> Result<Value, String> {
    let result = scrap_value(
        amount_in(payload, "original_cost")?,
        amount_in(payload, "accumulated_depreciation")?,
        amount_in(payload, "disposal_cost")?,
        amount_in(payload, "proceeds_from_sale")?,
    );
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResidualValueResult {
    #[serde(serialize_with = "two_places")]
    pub original_cost: Money,
    pub depreciation_rate: Money,
    pub useful_life_years: i32,
    #[serde(serialize_with = "two_places")]
    pub total_depreciation: Money,
    #[serde(serialize_with = "two_places")]
    pub residual_value: Money,
}

/// Straight-line residual value, floored at zero: a rate and life that would
/// depreciate past the cost report nothing rather than a negative asset.
pub fn residual_value(
    original_cost: Money,
    depreciation_rate: Money,
    useful_life_years: i32,
) -> ResidualValueResult {
    let total_depreciation = original_cost
        .times(&depreciation_rate)
        .times(&Money::from_i64(useful_life_years as i64));
    let residual = original_cost.minus(&total_depreciation);
    ResidualValueResult {
        original_cost,
        depreciation_rate,
        useful_life_years,
        total_depreciation,
        residual_value: residual.max_zero(),
    }
}

/// `/residual-value`.
pub fn residual_value_from_json(payload: &Value) -> Result<Value, String> {
    let result = residual_value(
        amount_in(payload, "original_cost")?,
        amount_in(payload, "depreciation_rate")?,
        i32::try_from(whole_in(payload, "useful_life_years")?)
            .map_err(|_| "useful_life_years is too large".to_string())?,
    );
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryNrvResult {
    #[serde(serialize_with = "two_places")]
    pub estimated_selling_price: Money,
    #[serde(serialize_with = "two_places")]
    pub estimated_completion_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub estimated_selling_expenses: Money,
    #[serde(serialize_with = "two_places")]
    pub net_realizable_value: Money,
    pub accounting_treatment: String,
}

/// `/NRV-inventory`: the NRV that inventory is written down to.
pub fn inventory_nrv(
    estimated_selling_price: Money,
    estimated_completion_cost: Money,
    estimated_selling_expenses: Money,
) -> InventoryNrvResult {
    let nrv = estimated_selling_price
        .minus(&estimated_completion_cost)
        .minus(&estimated_selling_expenses);
    InventoryNrvResult {
        estimated_selling_price,
        estimated_completion_cost,
        estimated_selling_expenses,
        net_realizable_value: nrv,
        accounting_treatment: "Write down inventory to NRV if NRV < Cost".to_string(),
    }
}

/// `/NRV-inventory`.
pub fn inventory_nrv_from_json(payload: &Value) -> Result<Value, String> {
    let result = inventory_nrv(
        amount_in(payload, "estimated_selling_price")?,
        amount_in(payload, "estimated_completion_cost")?,
        amount_in(payload, "estimated_selling_expenses")?,
    );
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompareCostNrvResult {
    #[serde(serialize_with = "two_places")]
    pub cost: Money,
    #[serde(serialize_with = "two_places")]
    pub selling_price: Money,
    #[serde(serialize_with = "two_places")]
    pub completion_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub selling_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub net_realizable_value: Money,
    #[serde(serialize_with = "two_places")]
    pub lower_of_cost_or_nrv: Money,
    pub write_down_required: bool,
    #[serde(serialize_with = "two_places")]
    pub write_down_amount: Money,
}

/// `/compare-cost-nrv`: the lower of cost and NRV, with the write-down to take.
///
/// Preserved quirk: a zero or negative NRV leaves the cost in place rather than
/// valuing the stock at nothing, so the endpoint reports cost as the carrying
/// amount while still flagging a write-down of the full cost.
pub fn compare_cost_nrv(
    cost: Money,
    selling_price: Money,
    completion_cost: Money,
    selling_cost: Money,
) -> CompareCostNrvResult {
    let nrv = selling_price.minus(&completion_cost).minus(&selling_cost);
    let lower = if nrv > Money::zero() {
        if nrv < cost {
            nrv.clone()
        } else {
            cost.clone()
        }
    } else {
        cost.clone()
    };
    let write_down = cost.minus(&nrv);
    CompareCostNrvResult {
        write_down_required: cost > nrv,
        cost,
        selling_price,
        completion_cost,
        selling_cost,
        net_realizable_value: nrv,
        lower_of_cost_or_nrv: lower,
        write_down_amount: write_down.max_zero(),
    }
}

/// `/compare-cost-nrv`.
pub fn compare_cost_nrv_from_json(payload: &Value) -> Result<Value, String> {
    let result = compare_cost_nrv(
        amount_in(payload, "cost")?,
        amount_in(payload, "selling_price")?,
        amount_in(payload, "completion_cost")?,
        amount_in(payload, "selling_cost")?,
    );
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn nrv_formula() {
        let r = net_realizable_value(
            Money::from_i64(100),
            Money::from_i64(15),
            Money::from_i64(5),
        );
        assert_eq!(r.net_realizable_value, m("80.0"));
        assert_eq!(r.formula, "100.00 - 15.00 - 5.00 = 80.00");
    }

    #[test]
    fn nrv_subtracts_exactly() {
        let r = net_realizable_value(
            Money::parse("100.10").unwrap(),
            Money::parse("15.05").unwrap(),
            Money::parse("5.02").unwrap(),
        );
        assert_eq!(r.net_realizable_value, m("80.03"));
    }

    #[test]
    fn scrap_zero_without_proceeds() {
        let r = scrap_value(
            Money::from_i64(10000),
            Money::from_i64(4000),
            Money::from_i64(500),
            Money::zero(),
        );
        assert_eq!(r.net_book_value, m("6000.0"));
        assert_eq!(r.scrap_value, m("0.0"));
        assert_eq!(r.gain_loss_on_disposal, m("-6000.0"));
    }

    #[test]
    fn residual_floored_at_zero() {
        let r = residual_value(Money::from_i64(10000), m("0.3"), 5);
        assert_eq!(r.total_depreciation, m("15000.0"));
        assert_eq!(r.residual_value, m("0.0"));
    }

    #[test]
    fn cost_nrv_write_down() {
        let r = compare_cost_nrv(
            Money::from_i64(100),
            Money::from_i64(100),
            Money::from_i64(10),
            Money::from_i64(5),
        );
        assert_eq!(r.net_realizable_value, m("85.0"));
        assert_eq!(r.lower_of_cost_or_nrv, m("85.0"));
        assert!(r.write_down_required);
        assert_eq!(r.write_down_amount, m("15.0"));
        assert!(
            !compare_cost_nrv(
                Money::from_i64(100),
                Money::from_i64(100),
                Money::from_i64(0),
                Money::from_i64(0)
            )
            .write_down_required
        );
    }
}
