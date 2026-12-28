//! What there is of an item, as it is answered.

use serde_json::{json, Value};

use vimbai_store::read::field;
use vimbai_store::StoreError;
use vimbai_units::quantities::Quantity;

use crate::measurements::stock_quantity::{budget, read_kept, shown as figure, ItemUnits};

/// The figure on the item. It is written in one step with the movement that made it, so the two cannot differ.
pub(crate) fn on_hand(item: &Value, units: &ItemUnits) -> Result<Quantity, StoreError> {
    read_kept(item, "held", &units.unit, &mut budget())
}

/// An item with what there is of it, and the same in `unit` when that is asked.
pub(crate) fn shown(item: &Value, unit: Option<&str>) -> Result<Value, StoreError> {
    let units = ItemUnits::of(item)?;
    let held = on_hand(item, &units)?;
    let mut answer = json!({
        "code": field(item, "code"),
        "name": field(item, "name"),
        "unit": item["unit"],
        "on_hand": figure(&held, &mut budget())?,
        "packages": packages(item)?,
        "relation": relation(item)?,
    });
    if let Some(unit) = unit {
        answer["on_hand_in"] = units.told_in(&held, unit)?;
    }
    Ok(answer)
}

/// The latest edition of each package, in digits.
fn packages(item: &Value) -> Result<Vec<Value>, StoreError> {
    let rows = item["packages"].as_array().map_or(&[][..], Vec::as_slice);
    let latest = |row: &&Value| {
        let newer = |other: &Value| {
            other["name"] == row["name"] && other["edition"].as_u64() > row["edition"].as_u64()
        };
        !rows.iter().any(newer)
    };
    rows.iter()
        .filter(latest)
        .map(|row| {
            let holds = match row["count"].as_str() {
                Some(_) => digits(row, "count")?,
                None => row["count"]
                    .as_u64()
                    .map_or(Value::Null, |count| json!(count.to_string())),
            };
            Ok(json!({
                "name": row["name"],
                "edition": row["edition"],
                "holds": holds,
                "of": row.get("of").cloned().unwrap_or(Value::Null),
            }))
        })
        .collect()
}

fn relation(item: &Value) -> Result<Value, StoreError> {
    match item.get("relation").filter(|one| one.is_object()) {
        None => Ok(Value::Null),
        Some(row) => Ok(json!({
            "quantity": digits(row, "quantity")?,
            "unit": row["unit"],
            "source": row["source"],
        })),
    }
}

fn digits(row: &Value, key: &str) -> Result<Value, StoreError> {
    let number = vimbai_units::derived::Unit::number();
    let budget = &mut budget();
    let value = read_kept(row, key, &number, budget)?;
    Ok(figure(&value, budget)?["quantity"].take())
}
