//! What to make when there is not enough of something: hours, material or room.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Product {
    product_id: String,
    #[serde(default)]
    product_name: String,
    #[serde(default)]
    demand: Option<Money>,
    contribution_per_unit: Money,
    factor_per_unit: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    limiting_factor: String,
    #[serde(default)]
    factor_type: String,
    total_available: Money,
    products: Vec<Product>,
}

/// The products by what they bring for one of what is short, before rounding. One that needs none of it comes first.
fn ranked(products: Vec<Product>) -> Result<Vec<(Product, Option<Money>)>, String> {
    let mut ranked = Vec::with_capacity(products.len());
    for product in products {
        not_below_zero(&product.factor_per_unit, "factor_per_unit")
            .map_err(|why| format!("{}: {why}", product.product_id))?;
        let brings = ratio(&product.contribution_per_unit, &product.factor_per_unit);
        ranked.push((product, brings));
    }
    ranked.sort_by(|(_, one), (_, two)| match (one, two) {
        (Some(one), Some(two)) => two.cmp(one),
        (one, two) => one.is_some().cmp(&two.is_some()),
    });
    Ok(ranked)
}

/// As many as are wanted of the best product, then of the next, until what is short is used up.
///
/// A product that loses money on each one is not made. Until 2026-12-27 it was.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    not_below_zero(&request.total_available, "total_available")?;
    let mut left = request.total_available.clone();
    let mut together = Money::zero();
    let mut plan = Map::new();
    let mut rows = Vec::with_capacity(request.products.len());
    for (place, (product, brings)) in ranked(request.products)?.into_iter().enumerate() {
        let named = |why: String| format!("{}: {why}", product.product_id);
        let demand = product
            .demand
            .as_ref()
            .ok_or_else(|| named("demand is needed".to_string()))?;
        not_below_zero(demand, "demand").map_err(named)?;
        let wanted = demand.times(&product.factor_per_unit);
        let units = if product.contribution_per_unit <= Money::zero() {
            Money::zero()
        } else if wanted <= left {
            demand.clone()
        } else {
            four_places_down(&left.over(&product.factor_per_unit))
        };
        left = left.minus(&units.times(&product.factor_per_unit));
        let contribution = units.times(&product.contribution_per_unit);
        together = together.plus(&contribution);
        plan.insert(product.product_id.clone(), as_sent(&units));
        rows.push(json!({
            "product_id": product.product_id,
            "product_name": product.product_name,
            "demand": as_sent(demand),
            "contribution_per_unit": as_sent(&product.contribution_per_unit),
            "factor_per_unit": as_sent(&product.factor_per_unit),
            "contribution_per_factor_unit": text_or_null(brings.as_ref(), 4),
            "ranking": place + 1,
            "units_to_produce": as_sent(&units),
            "total_contribution": text(&contribution, 2),
        }));
    }
    Ok(json!({
        "limiting_factor": request.limiting_factor,
        "factor_type": request.factor_type,
        "total_available": as_sent(&request.total_available),
        "factor_used": as_sent(&request.total_available.minus(&left)),
        "factor_remaining": as_sent(&left),
        "total_contribution": text(&together, 2),
        "products": rows,
        "optimal_production_plan": plan,
    }))
}

/// Never more than there is: a part of a unit is cut after four places, not rounded.
fn four_places_down(units: &Money) -> Money {
    let places = Money::from_i64(10_000);
    units.times(&places).truncate().over(&places)
}

#[derive(Debug, Clone, Deserialize)]
struct Comparison {
    products: Vec<Product>,
}

pub fn compare_from_json(payload: &Value) -> Result<Value, String> {
    let request: Comparison = read(payload)?;
    let rows: Vec<Value> = ranked(request.products)?
        .iter()
        .enumerate()
        .map(|(place, (product, brings))| {
            json!({
                "product_id": product.product_id,
                "product_name": product.product_name,
                "contribution_per_unit": as_sent(&product.contribution_per_unit),
                "factor_per_unit": as_sent(&product.factor_per_unit),
                "contribution_per_factor_unit": text_or_null(brings.as_ref(), 4),
                "ranking": place + 1,
            })
        })
        .collect();
    Ok(json!({ "ranked_products": rows }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(id: &str, demand: i64, brings: i64, needs: i64) -> Value {
        json!({"product_id": id, "demand": demand, "contribution_per_unit": brings, "factor_per_unit": needs})
    }

    fn plan(available: i64, products: Vec<Value>) -> Value {
        analyse_from_json(&json!({"total_available": available, "products": products})).unwrap()
    }

    #[test]
    fn the_best_for_each_hour_comes_first() {
        // a brings 10 an hour and b 15
        let answer = plan(
            1000,
            vec![product("a", 600, 20, 2), product("b", 400, 15, 1)],
        );
        assert_eq!(answer["products"][0]["product_id"], json!("b"));
        assert_eq!(
            answer["optimal_production_plan"],
            json!({"a": "300.00", "b": "400.00"})
        );
        assert_eq!(answer["total_contribution"], json!("12000.00"));
        assert_eq!(answer["factor_remaining"], json!("0.00"));
    }

    #[test]
    fn a_product_that_loses_money_is_not_made() {
        let answer = plan(
            1000,
            vec![product("a", 100, 5, 1), product("b", 100, -5, 1)],
        );
        assert_eq!(
            answer["optimal_production_plan"],
            json!({"a": "100.00", "b": "0.00"})
        );
        assert_eq!(answer["total_contribution"], json!("500.00"));
        assert_eq!(answer["factor_remaining"], json!("900.00"));
    }

    #[test]
    fn no_more_is_made_than_there_is_material_for() {
        let answer = plan(10, vec![product("a", 100, 5, 3)]);
        assert_eq!(answer["optimal_production_plan"]["a"], json!("3.3333"));
        assert_eq!(answer["factor_used"], json!("9.9999"));
    }

    #[test]
    fn what_needs_none_of_it_is_made_as_wanted() {
        let answer = plan(0, vec![product("a", 10, 5, 3), product("free", 7, 1, 0)]);
        assert_eq!(
            answer["optimal_production_plan"],
            json!({"a": "0.00", "free": "7.00"})
        );
        assert_eq!(
            answer["products"][0]["contribution_per_factor_unit"],
            Value::Null
        );
    }

    #[test]
    fn a_comparison_needs_no_demand_and_a_plan_does() {
        let products =
            json!([{"product_id": "a", "contribution_per_unit": 20, "factor_per_unit": 3}]);
        let ranked = compare_from_json(&json!({"products": products})).unwrap();
        assert_eq!(
            ranked["ranked_products"][0]["contribution_per_factor_unit"],
            json!("6.6667")
        );
        assert!(analyse_from_json(&json!({"total_available": 1, "products": products})).is_err());
    }
}
