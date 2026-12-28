//! One movement of stock.

use serde_json::{json, Value};

use vimbai_common::ids::service_id;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{
    BookScope, BookTextQuery, Graph, Records, StoreError, INVENTORY_ITEM, INVENTORY_MOVEMENT,
};
use vimbai_units::quantities::Quantity;

use crate::items::inventory_item::held;
use crate::measurements::stock_quantity::{
    budget, kept, read_kept, said, shown, Counted, ItemUnits,
};
use crate::stock::stock_balance;

/// What happened, and whether there is more or less afterwards.
const HAPPENED: [(&str, bool); 8] = [
    ("opening", true),
    ("received", true),
    ("returned_by_customer", true),
    ("found", true),
    ("sold", false),
    ("used", false),
    ("lost", false),
    ("returned_to_supplier", false),
];

/// How often a movement is tried again when others change the same item at the same moment.
const TRIES: usize = 20;

pub(super) fn day_of(payload: &Value, today: &str) -> Result<CivilDate, StoreError> {
    let said = text(payload, "date");
    let day = if said.trim().is_empty() {
        today
    } else {
        said.trim()
    };
    read_date(day).map_err(|_| refused("The date has to be written like 2027-01-31."))
}

/// `POST /inventory/items/{code}/movements`: stock came in or went out, in any unit the item can be counted in.
///
/// A `reference`, such as the number of an invoice, is used once for an item: the same movement sent twice is recorded once.
pub fn record(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    payload: &Value,
    today: &str,
    now: i64,
) -> Result<Value, StoreError> {
    let happened = text(payload, "what").trim().to_lowercase();
    let more = HAPPENED
        .iter()
        .find_map(|&(one, more)| (one == happened).then_some(more))
        .ok_or_else(|| {
            let all: Vec<&str> = HAPPENED.iter().map(|(one, _)| *one).collect();
            refused(&format!(
                "what has to say what happened: {}.",
                all.join(", ")
            ))
        })?;
    let day = day_of(payload, today)?;
    let reference = text(payload, "reference").trim().to_owned();
    let note = text(payload, "note").trim().to_owned();
    changed(
        graph,
        scope,
        code,
        |item, units, movements| {
            let Counted {
                stock,
                said_figure,
                said_unit,
                package,
            } = units.count(payload, day)?;
            let movement = json!({
                "what": happened,
                "direction": if more { "in" } else { "out" },
                "said_quantity": said_figure,
                "said_unit": said_unit,
                "package": package,
                "stock_quantity": kept(&stock),
                "unit": item["unit"],
                "unit_reference": item["unit_reference"],
                "date": day.to_string(),
                "reference": reference,
                "note": note,
            });
            if !reference.is_empty() {
                let same = |one: &&Value| field(one, "reference") == reference;
                if let Some(before) = movements.iter().find(same) {
                    let alike = ["what", "stock_quantity", "date"]
                        .iter()
                        .all(|key| before[*key] == movement[*key]);
                    return if alike {
                        Ok(Step::Done(before.clone()))
                    } else {
                        Err(StoreError::Conflict(format!(
                            "{reference} was already used for another movement of this item."
                        )))
                    };
                }
            }
            Ok(Step::Move(stock, more, movement))
        },
        now,
    )
}

pub(super) enum Step {
    /// It is on record already.
    Done(Value),
    /// So much more, or less, and what to write about it.
    Move(Quantity, bool, Value),
}

/// Changes how much there is and writes down why, both or neither. When somebody else was first, it is worked out again from what there
/// is then, so two sales can never sell the same last item.
pub(super) fn changed(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    step: impl Fn(&Value, &ItemUnits, &[Value]) -> Result<Step, StoreError>,
    now: i64,
) -> Result<Value, StoreError> {
    for _ in 0..TRIES {
        let item = held(graph, scope, code)?;
        let units = ItemUnits::of(&item)?;
        let movements = of_item(graph, scope, &item)?;
        let (stock, more, mut movement) = match step(&item, &units, &movements)? {
            Step::Done(before) => return answer(&before, &item),
            Step::Move(stock, more, movement) => (stock, more, movement),
        };
        let budget = &mut budget();
        let before = stock_balance::on_hand(&item, &units)?;
        let after = if more {
            before.plus(&stock, budget)
        } else {
            before.minus(&stock, budget)
        }
        .map_err(said)?;
        if after.is_negative() {
            let there = shown(&before, budget)?;
            return Err(refused(&format!(
                "There is only {} {} of {} in stock.",
                field(&there, "quantity"),
                field(&there, "unit"),
                field(&item, "name")
            )));
        }
        let last = movements
            .iter()
            .filter_map(|one| one["place"].as_u64())
            .max();
        for (key, value) in [
            ("id", json!(service_id())),
            ("item_id", item["id"].clone()),
            ("place", json!(last.unwrap_or(0) + 1)),
            ("held_after", json!(kept(&after))),
            ("by", json!(scope.user_id)),
            ("at", json!(now)),
        ] {
            movement[key] = value;
        }
        let written = Records::new(graph, INVENTORY_ITEM).archive_revision(
            scope,
            field(&item, "id"),
            field(&item, "revision"),
            &json!({"held": kept(&after), "revision": service_id()}),
            INVENTORY_MOVEMENT,
            &movement,
        );
        match written {
            Ok(_) => return answer(&movement, &held(graph, scope, code)?),
            Err(StoreError::Conflict(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Err(StoreError::Conflict(
        "Many people are changing this item at the same moment. Try again.".into(),
    ))
}

fn answer(movement: &Value, item: &Value) -> Result<Value, StoreError> {
    Ok(json!({
        "movement": movement_shown(movement)?,
        "item": stock_balance::shown(item, None)?,
    }))
}

/// Every movement of an item, the first one first.
pub(super) fn of_item(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    item: &Value,
) -> Result<Vec<Value>, StoreError> {
    let movements = Records::new(graph, INVENTORY_MOVEMENT);
    let mut all = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = movements.list_by_text(
            scope,
            BookTextQuery {
                equals: Some(("item_id", field(item, "id"))),
                missing: None,
                order_by: "id",
                descending: false,
                after_id: after.as_deref(),
                limit: PAGE,
            },
        )?;
        let full = page.len() == PAGE;
        after = page.last().map(|one| field(one, "id").to_owned());
        all.extend(page);
        if !full {
            break;
        }
    }
    all.sort_by_key(|one| one["place"].as_u64());
    Ok(all)
}

const PAGE: usize = 1000;

fn movement_shown(movement: &Value) -> Result<Value, StoreError> {
    let budget = &mut budget();
    let unit = vimbai_units::registry::bundled()
        .read_reference(field(movement, "unit_reference"), budget)
        .map_err(|_| StoreError::Graph("the unit of a stock movement cannot be read".into()))?;
    let mut stock =
        |key| read_kept(movement, key, &unit, budget).and_then(|one| shown(&one, budget));
    Ok(json!({
        "id": movement["id"],
        "what": movement["what"],
        "direction": movement["direction"],
        "quantity": movement["said_quantity"],
        "unit": movement["said_unit"],
        "package": movement["package"],
        "stock": stock("stock_quantity")?,
        "on_hand_after": stock("held_after")?,
        "date": movement["date"],
        "reference": movement["reference"],
        "note": movement["note"],
        "takes_back": movement.get("takes_back").cloned().unwrap_or(Value::Null),
        "by": movement["by"],
    }))
}

/// `GET /inventory/items/{code}/movements`: everything that happened to an item, the latest first.
pub fn list(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
) -> Result<Value, StoreError> {
    let item = held(graph, scope, code)?;
    let movements = of_item(graph, scope, &item)?;
    let rows: Result<Vec<Value>, _> = movements.iter().rev().map(movement_shown).collect();
    Ok(json!({"item": stock_balance::shown(&item, None)?, "movements": rows?}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::inventory_item::{add, one, repack};
    use vimbai_store::fake::MemoryGraph;

    const DAY: &str = "2027-01-05";

    fn shop() -> (MemoryGraph, BookScope) {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let soap = json!({"code": "SOAP", "name": "Soap", "unit": "item",
                          "packages": [{"name": "carton", "holds": "12", "of": "item"}]});
        add(&graph, &scope, &soap, 1).expect("added");
        (graph, scope)
    }

    fn moved(shop: &(MemoryGraph, BookScope), payload: Value) -> Result<Value, StoreError> {
        record(&shop.0, &shop.1, "SOAP", &payload, DAY, 2)
    }

    fn there(shop: &(MemoryGraph, BookScope)) -> Value {
        one(&shop.0, &shop.1, "SOAP", &json!({})).expect("an item")["on_hand"]["quantity"].clone()
    }

    #[test]
    fn bought_in_cartons_and_sold_one_by_one() {
        let shop = shop();
        moved(
            &shop,
            json!({"what": "received", "quantity": 3, "unit": "carton"}),
        )
        .expect("in");
        moved(&shop, json!({"what": "sold", "quantity": "5"})).expect("out");
        moved(
            &shop,
            json!({"what": "sold", "quantity": "0.5", "unit": "dozen"}),
        )
        .expect("out");
        assert_eq!(there(&shop), json!("25"));
        // no more than there is, and nothing is written about it
        let error = moved(
            &shop,
            json!({"what": "sold", "quantity": "3", "unit": "carton"}),
        );
        assert!(error
            .expect_err("too much")
            .to_string()
            .contains("only 25 item of Soap"));
        let all = list(&shop.0, &shop.1, "SOAP").expect("movements");
        let rows = all["movements"].as_array().expect("rows");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2]["quantity"], json!("3"));
        assert_eq!(rows[2]["unit"], json!("carton"));
        assert_eq!(rows[2]["stock"]["quantity"], json!("36"));
        assert_eq!(rows[0]["on_hand_after"]["quantity"], json!("25"));
    }

    #[test]
    fn many_people_cannot_sell_the_same_item() {
        let shop = shop();
        moved(&shop, json!({"what": "received", "quantity": 5})).expect("in");
        let sale = json!({"what": "sold", "quantity": 1});
        let sold = std::thread::scope(|all| {
            let sales: Vec<_> = (0..8)
                .map(|_| all.spawn(|| moved(&shop, sale.clone()).is_ok()))
                .collect();
            sales
                .into_iter()
                .filter_map(|one| one.join().ok())
                .filter(|sold| *sold)
                .count()
        });
        assert_eq!(sold, 5);
        assert_eq!(there(&shop), json!("0"));
        let all = list(&shop.0, &shop.1, "SOAP").expect("movements");
        assert_eq!(all["movements"].as_array().map(Vec::len), Some(6));
    }

    #[test]
    fn a_smaller_carton_does_not_change_what_was_recorded() {
        let shop = shop();
        moved(
            &shop,
            json!({"what": "received", "quantity": 3, "unit": "carton"}),
        )
        .expect("in");
        let smaller = json!({"name": "carton", "holds": "10", "of": "item"});
        repack(&shop.0, &shop.1, "SOAP", &smaller, 3).expect("repacked");
        moved(
            &shop,
            json!({"what": "received", "quantity": 1, "unit": "carton"}),
        )
        .expect("in");
        assert_eq!(there(&shop), json!("46"));
        let all = list(&shop.0, &shop.1, "SOAP").expect("movements");
        assert_eq!(all["movements"][1]["stock"]["quantity"], json!("36"));
        assert_eq!(all["movements"][1]["package"], json!("carton@1"));
        assert_eq!(all["movements"][0]["package"], json!("carton@2"));
    }

    #[test]
    fn a_movement_sent_twice_is_recorded_once() {
        let shop = shop();
        let came =
            json!({"what": "received", "quantity": 2, "unit": "carton", "reference": "GRN-1"});
        let first = moved(&shop, came.clone()).expect("in");
        let second = moved(&shop, came).expect("the same");
        assert_eq!(first["movement"]["id"], second["movement"]["id"]);
        assert_eq!(there(&shop), json!("24"));
        let other = json!({"what": "received", "quantity": 1, "reference": "GRN-1"});
        assert!(matches!(moved(&shop, other), Err(StoreError::Conflict(_))));
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        let shop = shop();
        for wrong in [
            json!({"quantity": 1}),
            json!({"what": "eaten", "quantity": 1}),
            json!({"what": "received"}),
            json!({"what": "received", "quantity": "1.5"}),
            json!({"what": "received", "quantity": 1, "unit": "kg"}),
            json!({"what": "received", "quantity": 1, "date": "tomorrow"}),
        ] {
            assert!(moved(&shop, wrong.clone()).is_err(), "{wrong}");
        }
        assert_eq!(there(&shop), json!("0"));
        let nothing = record(
            &shop.0,
            &shop.1,
            "NONE",
            &json!({"what": "received", "quantity": 1}),
            DAY,
            2,
        );
        assert!(nothing.is_err());
    }

    #[test]
    fn thirds_of_a_kilogram_are_never_lost() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        // kept in pounds and moved in kilograms, which is a figure without an end
        let nails = json!({"code": "SOAP", "name": "Nails", "unit": "lb"});
        add(&graph, &scope, &nails, 1).expect("added");
        let shop = (graph, scope);
        moved(
            &shop,
            json!({"what": "received", "quantity": 1, "unit": "kg"}),
        )
        .expect("in");
        for _ in 0..10 {
            moved(
                &shop,
                json!({"what": "sold", "quantity": "0.1", "unit": "kg"}),
            )
            .expect("out");
        }
        assert_eq!(there(&shop), json!("0"));
    }
}
