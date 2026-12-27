//! The material, the work and the other costs that go straight into a product.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, read};
use vimbai_common::Money;

fn answer(product_id: &str, period: &str, parts: [&Money; 3]) -> Value {
    let [materials, labour, expenses] = parts.map(as_sent);
    let prime = as_sent(&Money::sum(parts));
    json!({
        "product_id": product_id,
        "period": period,
        "direct_materials": materials,
        "direct_labor": labour,
        "direct_expenses": expenses,
        "prime_cost": prime,
        "cost_breakdown": {
            "direct_materials": materials,
            "direct_labor": labour,
            "direct_expenses": expenses,
            "prime_cost": prime,
        },
    })
}

#[derive(Debug, Clone, Deserialize)]
struct Parts {
    #[serde(default)]
    product_id: String,
    #[serde(default)]
    period: String,
    direct_materials: Money,
    direct_labor: Money,
    #[serde(default)]
    direct_expenses: Money,
}

pub fn prime_cost_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Parts = read(payload)?;
    Ok(answer(
        &sent.product_id,
        &sent.period,
        [
            &sent.direct_materials,
            &sent.direct_labor,
            &sent.direct_expenses,
        ],
    ))
}

#[derive(Debug, Clone, Deserialize)]
struct Item {
    #[serde(default)]
    item_name: String,
    item_type: String,
    amount: Money,
    product_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Items {
    #[serde(default)]
    product_id: String,
    #[serde(default)]
    period: String,
    items: Vec<Item>,
}

/// The costs of one product, from a list.
///
/// An item of another product is left out, and one that names no product is this one's. One of an unknown kind is named in
/// `not_counted`. Until 2026-12-27 items without a product, and of the kinds `material` and `labor`, were left out without
/// a word, and the prime cost was nothing.
pub fn from_items_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Items = read(payload)?;
    let mut parts = [Money::zero(), Money::zero(), Money::zero()];
    let mut not_counted = Vec::new();
    let its_own = |item: &&Item| {
        item.product_id
            .as_ref()
            .is_none_or(|product| *product == sent.product_id)
    };
    for item in sent.items.iter().filter(its_own) {
        let part = match item.item_type.as_str() {
            "direct_material" | "direct_materials" | "material" | "materials" => &mut parts[0],
            "direct_labor" | "direct_labour" | "labor" | "labour" => &mut parts[1],
            "direct_expense" | "direct_expenses" | "expense" | "expenses" => &mut parts[2],
            _ => {
                not_counted.push(item.item_name.as_str());
                continue;
            }
        };
        *part = part.plus(&item.amount);
    }
    let mut answer = answer(&sent.product_id, &sent.period, parts.each_ref());
    answer["not_counted"] = json!(not_counted);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_together() {
        let answer = prime_cost_from_json(&json!({
            "product_id": "p", "direct_materials": 10, "direct_labor": 20, "direct_expenses": 5
        }))
        .unwrap();
        assert_eq!(answer["prime_cost"], json!("35.00"));
        assert_eq!(answer["cost_breakdown"]["direct_labor"], json!("20.00"));
    }

    #[test]
    fn items_of_this_product_count_whatever_their_kind_is_called() {
        let item = |kind: &str, amount: i64, product: Value| json!({"item_name": kind, "item_type": kind, "amount": amount, "product_id": product});
        let answer = from_items_from_json(&json!({"product_id": "p", "items": [
            item("direct_material", 100, json!("p")),
            item("material", 10, Value::Null),
            item("labour", 20, Value::Null),
            item("direct_expense", 5, json!("p")),
            item("direct_material", 999, json!("other")),
            item("rent", 50, Value::Null)
        ]}))
        .unwrap();
        assert_eq!(answer["direct_materials"], json!("110.00"));
        assert_eq!(answer["prime_cost"], json!("135.00"));
        assert_eq!(answer["not_counted"], json!(["rent"]));
    }
}
