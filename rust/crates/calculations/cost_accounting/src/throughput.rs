//! Earning the most from the machine or the person everything waits for.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, percent, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Product {
    name: String,
    selling_price: Money,
    material_cost: Money,
    time_on_constraint: Money,
    demand: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    operating_expenses: Money,
    products: Vec<Product>,
    available_constraint_minutes: Money,
}

/// Whole units of the product that earns the most in a minute, then of the next, while there are minutes.
///
/// When there is no time for all that is wanted of one, the minutes left over go to the next. A product that costs more than
/// it is sold for is not made. The minutes have to be sent: until 2026-12-27 they were 480 when nobody said.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let available = &request.available_constraint_minutes;
    not_below_zero(available, "available_constraint_minutes")?;
    let mut ranked = Vec::with_capacity(request.products.len());
    for product in &request.products {
        let named = |why: String| format!("{}: {why}", product.name);
        not_below_zero(&product.time_on_constraint, "time_on_constraint").map_err(named)?;
        not_below_zero(&product.demand, "demand").map_err(named)?;
        let earns = product.selling_price.minus(&product.material_cost);
        let in_a_minute = ratio(&earns, &product.time_on_constraint);
        ranked.push((product, earns, in_a_minute));
    }
    // one that needs no time there is not held up by it
    ranked.sort_by(|(_, _, one), (_, _, two)| match (one, two) {
        (Some(one), Some(two)) => two.cmp(one),
        (one, two) => one.is_some().cmp(&two.is_some()),
    });

    let mut left = available.clone();
    let mut together = Money::zero();
    let mut mix = Vec::with_capacity(ranked.len());
    for (product, earns, _) in &ranked {
        let wanted = product.demand.truncate();
        let produce = if *earns <= Money::zero() {
            Money::zero()
        } else if wanted.times(&product.time_on_constraint) <= left {
            wanted
        } else {
            left.over(&product.time_on_constraint).truncate()
        };
        left = left.minus(&produce.times(&product.time_on_constraint));
        let contribution = earns.times(&produce);
        together = together.plus(&contribution);
        mix.push(json!({
            "product": product.name,
            "produce": produce.to_fixed(0),
            "demand": as_sent(&product.demand),
            "throughput_contribution": text(&contribution, 2),
        }));
    }
    let profit = together.minus(&request.operating_expenses);
    let ranking: Vec<Value> = ranked
        .iter()
        .map(|(product, earns, in_a_minute)| {
            json!({
                "name": product.name,
                "throughput_per_unit": as_sent(earns),
                "tpm": text_or_null(in_a_minute.as_ref(), 4),
            })
        })
        .collect();
    Ok(json!({
        "company_id": request.company_id,
        "total_throughput": text(&together, 2),
        "operating_expenses": as_sent(&request.operating_expenses),
        "net_profit": text(&profit, 2),
        "roi": text_or_null(percent(&profit, &request.operating_expenses).as_ref(), 2),
        "product_ranking": ranking,
        "optimal_mix": mix,
        "constraint_utilization": text_or_null(percent(&available.minus(&left), available).as_ref(), 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(name: &str, price: i64, time: i64, demand: i64) -> Value {
        json!({"name": name, "selling_price": price, "material_cost": 20, "time_on_constraint": time, "demand": demand})
    }

    fn ask(minutes: i64, products: Vec<Value>) -> Value {
        analyse_from_json(&json!({
            "operating_expenses": 1000, "available_constraint_minutes": minutes, "products": products
        }))
        .unwrap()
    }

    #[test]
    fn the_most_in_a_minute_comes_first() {
        // a earns 15 a minute, b 20
        let answer = ask(100, vec![product("a", 50, 2, 40), product("b", 40, 1, 50)]);
        assert_eq!(answer["product_ranking"][0]["name"], json!("b"));
        assert_eq!(answer["optimal_mix"][0]["produce"], json!("50"));
        assert_eq!(answer["optimal_mix"][1]["produce"], json!("25"));
        assert_eq!(answer["total_throughput"], json!("1750.00"));
        assert_eq!(answer["net_profit"], json!("750.00"));
        assert_eq!(answer["roi"], json!("75.00"));
        assert_eq!(answer["constraint_utilization"], json!("100.00"));
    }

    #[test]
    fn minutes_left_over_go_to_the_next() {
        // three of a take 9 of the 10 minutes, and there is one for b
        let answer = ask(10, vec![product("a", 80, 3, 5), product("b", 25, 1, 5)]);
        assert_eq!(answer["optimal_mix"][0]["produce"], json!("3"));
        assert_eq!(answer["optimal_mix"][1]["produce"], json!("1"));
        let alone = ask(10, vec![product("a", 80, 3, 5)]);
        assert_eq!(alone["constraint_utilization"], json!("90.00"));
    }

    #[test]
    fn what_costs_more_than_its_price_is_not_made() {
        let answer = ask(100, vec![product("a", 10, 1, 50)]);
        assert_eq!(answer["optimal_mix"][0]["produce"], json!("0"));
        assert_eq!(answer["total_throughput"], json!("0.00"));
    }

    #[test]
    fn the_minutes_have_to_be_sent() {
        let why = analyse_from_json(&json!({"operating_expenses": 1, "products": []})).unwrap_err();
        assert!(why.contains("available_constraint_minutes"));
    }
}
