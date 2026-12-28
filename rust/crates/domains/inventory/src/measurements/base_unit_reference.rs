//! The units that can be chosen.

use serde_json::{json, Value};

use vimbai_store::read::text;
use vimbai_store::StoreError;
use vimbai_units::derived::Unit;
use vimbai_units::discovery::everyday;
use vimbai_units::registry::bundled;

use super::stock_quantity::{budget, said};

fn row(unit: &Unit) -> Value {
    let alone = unit.alone();
    json!({
        "unit": unit.to_string(),
        "reference": unit.reference(),
        "name": alone.map_or_else(|| unit.to_string(), |one| one.one.clone()),
        "plural": alone.map_or_else(|| unit.to_string(), |one| one.many.clone()),
        "kind": alone.map_or("", |one| one.kind.name()),
    })
}

/// `GET /inventory/units`: the everyday units, or with `search` every unit that is written or called that way.
pub fn units(query: &Value) -> Result<Value, StoreError> {
    let budget = &mut budget();
    let search = text(query, "search").trim().to_owned();
    let mut found: Vec<Unit> = Vec::new();
    if search.is_empty() {
        for one in everyday() {
            found.push(bundled().read(one, budget).map_err(said)?);
        }
    } else {
        // `kilogram` and `kg/ha` are read and are not in the list itself
        found.extend(bundled().read(&search, budget).ok());
        for one in bundled().search(&search) {
            let id = one.id.unit().to_string();
            let unit = bundled().read(&id, budget).map_err(said)?;
            if !found.contains(&unit) {
                found.push(unit);
            }
        }
    }
    Ok(json!({"units": found.iter().map(row).collect::<Vec<_>>()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_offered_and_found() {
        let names = |search: &str| -> Vec<Value> {
            let found = units(&json!({"search": search})).expect("units");
            let rows = found["units"].as_array().expect("rows").clone();
            rows.into_iter().map(|row| row["name"].clone()).collect()
        };
        assert_eq!(names("")[0], json!("item"));
        assert_eq!(names("kilogram")[0], json!("kilogram"));
        assert_eq!(
            names("gallon"),
            [json!("imperial gallon"), json!("US gallon")]
        );
        assert!(names("smoot").is_empty());
    }
}
