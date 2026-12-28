//! One thing a business keeps in stock.

use serde_json::{json, Value};

use vimbai_common::hash::sha256_hex;
use vimbai_common::ids::service_id;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{
    BookScope, Graph, Records, StoreError, INVENTORY_ITEM, INVENTORY_ITEM_REVISION,
};

use crate::measurements::stock_quantity::{figure_of, ItemUnits, NOTHING};
use crate::stock::stock_balance;

/// The code is the business's own, and there is one item for each code in a Book. So the identity is made from it, and a request that is
/// sent twice finds the first item.
fn id_of(scope: &BookScope, code: &str) -> String {
    let named = sha256_hex(format!("{}\n{code}", scope.book_id).as_bytes());
    format!("item-{}", &named[..32])
}

fn code_of(said: &str) -> Result<&str, StoreError> {
    let code = said.trim();
    if code.is_empty() || code.len() > 64 || code.chars().any(char::is_control) {
        return Err(refused(
            "Give the item a code of your own, of at most 64 letters.",
        ));
    }
    Ok(code)
}

/// `POST /inventory/items`: something new to keep in stock. There is none of it until some comes in.
pub fn add(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    now: i64,
) -> Result<Value, StoreError> {
    let code = text(payload, "code");
    let code = code_of(&code)?;
    let name = text(payload, "name").trim().to_owned();
    if name.is_empty() {
        return Err(refused("Say what the item is called."));
    }
    let units = ItemUnits::stated(payload)?;
    let id = id_of(scope, code);
    let mut item = units.record();
    for (key, value) in [
        ("id", json!(id)),
        ("code", json!(code)),
        ("name", json!(name)),
        ("held", json!(NOTHING)),
        ("revision", json!(service_id())),
        ("added_at", json!(now)),
    ] {
        item[key] = value;
    }
    let items = Records::new(graph, INVENTORY_ITEM);
    match items.create(scope, &item) {
        Ok(_) => stock_balance::shown(&items.get(scope, &id)?, None),
        Err(error) => match items.get(scope, &id) {
            Ok(held)
                if ["name", "unit", "packages", "relation"]
                    .iter()
                    .all(|key| held[*key] == item[*key]) =>
            {
                stock_balance::shown(&held, None)
            }
            Ok(_) => Err(StoreError::Conflict(format!(
                "There is already an item with the code {code}."
            ))),
            Err(_) => Err(error),
        },
    }
}

pub(crate) fn held(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
) -> Result<Value, StoreError> {
    let code = code_of(code)?;
    Records::new(graph, INVENTORY_ITEM).get(scope, &id_of(scope, code))
}

/// `PUT /inventory/items/{code}/packages`: what a package holds from now on. Movements recorded before keep what it held then.
pub fn repack(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    payload: &Value,
    now: i64,
) -> Result<Value, StoreError> {
    let item = held(graph, scope, code)?;
    let mut units = ItemUnits::of(&item)?;
    units.add_package(payload)?;
    let mut patch = units.record();
    patch["revision"] = json!(service_id());
    let answer = Records::new(graph, INVENTORY_ITEM).archive_revision(
        scope,
        field(&item, "id"),
        field(&item, "revision"),
        &patch,
        INVENTORY_ITEM_REVISION,
        &json!({
            "id": service_id(),
            "item_id": field(&item, "id"),
            "packages": item["packages"],
            "by": scope.user_id,
            "at": now,
        }),
    );
    match answer {
        Ok(_) => stock_balance::shown(&held(graph, scope, code)?, None),
        Err(StoreError::Conflict(_)) => Err(StoreError::Conflict(
            "This item changed at the same moment. Look at it again first.".into(),
        )),
        Err(error) => Err(error),
    }
}

/// `GET /inventory/items`: everything in stock, by name.
pub fn list(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {
    let mut rows = Records::new(graph, INVENTORY_ITEM).every(scope)?;
    rows.sort_by(|one, other| {
        (field(one, "name"), field(one, "code")).cmp(&(field(other, "name"), field(other, "code")))
    });
    let shown = rows.iter().map(|row| stock_balance::shown(row, None));
    Ok(json!({"items": shown.collect::<Result<Vec<_>, _>>()?}))
}

/// `GET /inventory/items/{code}`: one item, with what there is of it in `unit` as well when that is asked.
pub fn one(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let unit = figure_of(query, "unit");
    stock_balance::shown(&held(graph, scope, code)?, unit.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn scope(book: &str) -> BookScope {
        BookScope::new("user-1", book)
    }

    #[test]
    fn a_code_is_one_item_in_its_book() {
        let graph = MemoryGraph::new();
        let eggs = json!({"code": "EGG", "name": "Eggs", "unit": "item"});
        let first = add(&graph, &scope("a"), &eggs, 1).expect("added");
        assert_eq!(first["on_hand"]["quantity"], json!("0"));
        // sent twice, it is found; another one under the same code is refused; another Book has its own
        assert_eq!(add(&graph, &scope("a"), &eggs, 2).expect("found"), first);
        let other = json!({"code": "EGG", "name": "Duck eggs", "unit": "item"});
        assert!(matches!(
            add(&graph, &scope("a"), &other, 3),
            Err(StoreError::Conflict(_))
        ));
        assert!(add(&graph, &scope("b"), &other, 3).is_ok());
        assert_eq!(
            list(&graph, &scope("a")).expect("items")["items"],
            json!([first])
        );
        assert!(one(&graph, &scope("c"), "EGG", &json!({})).is_err());
    }

    #[test]
    fn an_item_needs_a_code_a_name_and_a_unit() {
        let graph = MemoryGraph::new();
        for wrong in [
            json!({"name": "Eggs", "unit": "item"}),
            json!({"code": "EGG", "unit": "item"}),
            json!({"code": "EGG", "name": "Eggs"}),
            json!({"code": "EGG", "name": "Eggs", "unit": "smoot"}),
            json!({"code": "EGG", "name": "Eggs", "unit": "gallon"}),
        ] {
            let answer = add(&graph, &scope("a"), &wrong, 1);
            assert!(matches!(answer, Err(StoreError::Invalid(_))), "{wrong}");
        }
    }
}
