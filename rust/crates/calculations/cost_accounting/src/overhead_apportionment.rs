//! Sharing a cost between the parts of the business that use it.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{not_below_zero, ratio, read, text, text_or_null, Lines};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Overhead {
    overhead_id: String,
    #[serde(default)]
    overhead_name: String,
    total_amount: Money,
    basis: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Centre {
    cost_centre_id: String,
    #[serde(default)]
    cost_centre_name: String,
    /// The basis is any other field: `floor_area`, `machine_value`, and so on.
    #[serde(flatten)]
    figures: Map<String, Value>,
}

/// The parts come to the whole, to the cent. A centre without a figure for the basis gets nothing, and is named. When no
/// centre has one there is nothing to share by, and the whole amount is in `unapportioned`.
fn apportion(overhead: &Overhead, period: &str, centres: &[Centre]) -> Result<Value, String> {
    let mut missing = Vec::new();
    let mut figures = Vec::with_capacity(centres.len());
    for centre in centres {
        let named = |why: String| format!("{}: {why}", centre.cost_centre_id);
        let figure = Lines::of(&centre.figures)
            .read(&overhead.basis)
            .map_err(named)?;
        if figure.is_none() {
            missing.push(centre.cost_centre_id.as_str());
        }
        let figure = figure.unwrap_or_default();
        not_below_zero(&figure, &overhead.basis).map_err(named)?;
        figures.push(figure);
    }
    let whole = Money::sum(&figures);
    let amounts = if whole.is_zero() {
        vec![Money::zero(); centres.len()]
    } else {
        overhead.total_amount.allocate(&figures, 2)
    };
    let left = overhead.total_amount.round(2).minus(&Money::sum(&amounts));
    let rows: Vec<Value> = centres
        .iter()
        .zip(figures.iter().zip(&amounts))
        .map(|(centre, (figure, amount))| {
            json!({
                "cost_centre_id": centre.cost_centre_id,
                "cost_centre_name": centre.cost_centre_name,
                "basis_value": figure.to_every_place(),
                "basis": overhead.basis,
                "proportion": text_or_null(ratio(figure, &whole).as_ref(), 6),
                "apportioned_amount": text(amount, 2),
            })
        })
        .collect();
    Ok(json!({
        "overhead_id": overhead.overhead_id,
        "overhead_name": overhead.overhead_name,
        "period": period,
        "total_overhead": text(&overhead.total_amount, 2),
        "cost_centre_apportionments": rows,
        "unapportioned": text(&left, 2),
        "missing_figures": missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct One {
    #[serde(flatten)]
    overhead: Overhead,
    period: String,
    cost_centre_data: Vec<Centre>,
}

pub fn apportion_from_json(payload: &Value) -> Result<Value, String> {
    let request: One = read(payload)?;
    apportion(
        &request.overhead,
        &request.period,
        &request.cost_centre_data,
    )
}

#[derive(Debug, Clone, Deserialize)]
struct Several {
    overheads: Vec<Overhead>,
    period: String,
    cost_centre_data: Vec<Centre>,
}

/// Several costs, each by its own basis, in the order they were sent.
pub fn several_from_json(payload: &Value) -> Result<Value, String> {
    let request: Several = read(payload)?;
    let shared: Vec<Value> = request
        .overheads
        .iter()
        .map(|overhead| apportion(overhead, &request.period, &request.cost_centre_data))
        .collect::<Result<_, _>>()?;
    Ok(json!({ "apportionments": shared }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(centres: Value) -> Result<Value, String> {
        apportion_from_json(&json!({
            "overhead_id": "o", "overhead_name": "Rent", "total_amount": 100, "basis": "floor_area", "period": "2026-01",
            "cost_centre_data": centres
        }))
    }

    #[test]
    fn a_cost_is_shared_by_the_basis() {
        let answer = ask(json!([
            {"cost_centre_id": "a", "floor_area": 3}, {"cost_centre_id": "b", "floor_area": "1"}, {"cost_centre_id": "c"}
        ]))
        .unwrap();
        let parts = &answer["cost_centre_apportionments"];
        assert_eq!(parts[0]["apportioned_amount"], json!("75.00"));
        assert_eq!(parts[1]["proportion"], json!("0.250000"));
        assert_eq!(parts[2]["apportioned_amount"], json!("0.00"));
        assert_eq!(answer["missing_figures"], json!(["c"]));
    }

    #[test]
    fn the_parts_come_to_the_whole() {
        let answer = ask(json!([
            {"cost_centre_id": "a", "floor_area": 1}, {"cost_centre_id": "b", "floor_area": 1}, {"cost_centre_id": "c", "floor_area": 1}
        ]))
        .unwrap();
        let parts = &answer["cost_centre_apportionments"];
        assert_eq!(parts[0]["apportioned_amount"], json!("33.34"));
        assert_eq!(parts[2]["apportioned_amount"], json!("33.33"));
        assert_eq!(answer["unapportioned"], json!("0.00"));
    }

    #[test]
    fn without_a_basis_nothing_is_shared() {
        let answer = ask(json!([{"cost_centre_id": "a", "floor_area": 0}])).unwrap();
        assert_eq!(answer["unapportioned"], json!("100.00"));
        assert_eq!(
            answer["cost_centre_apportionments"][0]["proportion"],
            Value::Null
        );
    }

    #[test]
    fn a_figure_that_cannot_be_read_is_refused() {
        assert!(ask(json!([{"cost_centre_id": "a", "floor_area": "large"}])).is_err());
        assert!(ask(json!([{"cost_centre_id": "a", "floor_area": -1}])).is_err());
    }

    #[test]
    fn several_costs_each_by_their_own_basis() {
        let answer = several_from_json(&json!({
            "period": "2026-01",
            "overheads": [
                {"overhead_id": "rent", "total_amount": 100, "basis": "floor_area"},
                {"overhead_id": "canteen", "total_amount": 30, "basis": "people"}
            ],
            "cost_centre_data": [
                {"cost_centre_id": "a", "floor_area": 1, "people": 1}, {"cost_centre_id": "b", "floor_area": 1, "people": 2}
            ]
        }))
        .unwrap();
        let second = &answer["apportionments"][1];
        assert_eq!(second["overhead_id"], json!("canteen"));
        assert_eq!(
            second["cost_centre_apportionments"][1]["apportioned_amount"],
            json!("20.00")
        );
    }
}
