//! What material cost against the plan: the part from its price, and the part from how much was used.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, read, text};
use vimbai_common::Money;

use crate::standard_cost::good_or_bad;

#[derive(Debug, Clone, Deserialize)]
struct Material {
    #[serde(default, alias = "material")]
    name: String,
    standard_price: Money,
    actual_price: Money,
    standard_quantity: Money,
    actual_quantity: Money,
}

impl Material {
    fn planned(&self) -> Money {
        self.standard_price.times(&self.standard_quantity)
    }

    fn spent(&self) -> Money {
        self.actual_price.times(&self.actual_quantity)
    }
}

/// The price counts for all that was used, and the use at the planned price, so that the two come to the whole.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Material = read(payload)?;
    let (planned, spent) = (sent.planned(), sent.spent());
    let price = sent
        .standard_price
        .minus(&sent.actual_price)
        .times(&sent.actual_quantity);
    let usage = sent
        .standard_quantity
        .minus(&sent.actual_quantity)
        .times(&sent.standard_price);
    let total = planned.minus(&spent);
    Ok(json!({
        "standard_price": as_sent(&sent.standard_price),
        "actual_price": as_sent(&sent.actual_price),
        "standard_quantity": as_sent(&sent.standard_quantity),
        "actual_quantity": as_sent(&sent.actual_quantity),
        "standard_cost": text(&planned, 2),
        "actual_cost": text(&spent, 2),
        "total_material_cost_variance": text(&total, 2),
        "price_variance": text(&price, 2),
        "usage_variance": text(&usage, 2),
        "total_check": text(&price.plus(&usage), 2),
        "overall": good_or_bad(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Materials {
    materials: Vec<Material>,
}

pub fn several_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Materials = read(payload)?;
    let planned: Vec<Money> = sent.materials.iter().map(Material::planned).collect();
    let spent: Vec<Money> = sent.materials.iter().map(Material::spent).collect();
    let rows: Vec<Value> = sent
        .materials
        .iter()
        .zip(planned.iter().zip(&spent))
        .map(|(material, (planned, spent))| {
            let name = Some(material.name.as_str()).filter(|name| !name.is_empty());
            json!({
                "material": name.unwrap_or("Unknown"),
                "standard_cost": text(planned, 2),
                "actual_cost": text(spent, 2),
                "variance": text(&planned.minus(spent), 2),
            })
        })
        .collect();
    let (planned, spent) = (Money::sum(&planned), Money::sum(&spent));
    let total = planned.minus(&spent);
    Ok(json!({
        "materials": rows,
        "total_standard_cost": text(&planned, 2),
        "total_actual_cost": text(&spent, 2),
        "total_variance": text(&total, 2),
        "overall": good_or_bad(&total),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dearer_price_and_more_used() {
        let answer = analyse_from_json(&json!({
            "standard_price": 5, "actual_price": 6, "standard_quantity": 10, "actual_quantity": 12
        }))
        .unwrap();
        assert_eq!(answer["price_variance"], json!("-12.00"));
        assert_eq!(answer["usage_variance"], json!("-10.00"));
        assert_eq!(answer["total_material_cost_variance"], json!("-22.00"));
        assert_eq!(answer["total_check"], json!("-22.00"));
        assert_eq!(answer["overall"], json!("Adverse"));
    }

    #[test]
    fn several_materials_together() {
        let answer = several_from_json(&json!({"materials": [
            {"name": "steel", "standard_price": 2, "actual_price": 2, "standard_quantity": 10, "actual_quantity": 9},
            {"standard_price": 1, "actual_price": 1, "standard_quantity": 5, "actual_quantity": 7}
        ]}))
        .unwrap();
        assert_eq!(answer["materials"][0]["variance"], json!("2.00"));
        assert_eq!(answer["materials"][1]["material"], json!("Unknown"));
        assert_eq!(answer["total_variance"], json!("0.00"));
        assert_eq!(answer["overall"], json!("None"));
    }
}
