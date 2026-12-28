//! Taking a movement back. The first one stays as it was written.

use serde_json::{json, Value};

use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, StoreError};

use crate::measurements::stock_quantity::{budget, read_kept};
use crate::movements::movement::{changed, day_of, Step};

/// `POST /inventory/items/{code}/movements/{id}/take-back`: the same amount in the other direction, once.
pub fn take_back(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    id: &str,
    payload: &Value,
    today: &str,
    now: i64,
) -> Result<Value, StoreError> {
    let day = day_of(payload, today)?;
    let why = text(payload, "note").trim().to_owned();
    changed(
        graph,
        scope,
        code,
        |_, units, movements| {
            let wrong = movements
                .iter()
                .find(|one| field(one, "id") == id)
                .ok_or(StoreError::NotFound)?;
            if !field(wrong, "takes_back").is_empty() {
                return Err(refused(
                    "This movement took another one back. Record what really happened instead.",
                ));
            }
            if let Some(before) = movements.iter().find(|one| field(one, "takes_back") == id) {
                return Ok(Step::Done(before.clone()));
            }
            let stock = read_kept(wrong, "stock_quantity", &units.unit, &mut budget())?;
            let more = field(wrong, "direction") == "out";
            let movement = json!({
                "what": "taken_back",
                "direction": if more { "in" } else { "out" },
                "said_quantity": wrong["said_quantity"],
                "said_unit": wrong["said_unit"],
                "package": wrong["package"],
                "stock_quantity": wrong["stock_quantity"],
                "unit": wrong["unit"],
                "unit_reference": wrong["unit_reference"],
                "date": day.to_string(),
                "reference": "",
                "note": why,
                "takes_back": id,
            });
            Ok(Step::Move(stock, more, movement))
        },
        now,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::inventory_item::{add, repack};
    use crate::movements::movement::{list, record};
    use vimbai_store::fake::MemoryGraph;

    #[test]
    fn a_mistake_is_taken_back_once_with_what_it_was() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let day = "2027-01-05";
        let soap = json!({"code": "SOAP", "name": "Soap", "unit": "item",
                          "packages": [{"name": "carton", "holds": "12", "of": "item"}]});
        add(&graph, &scope, &soap, 1).expect("added");
        let come = json!({"what": "received", "quantity": 2, "unit": "carton"});
        let come = record(&graph, &scope, "SOAP", &come, day, 1).expect("in");
        let id = field(&come["movement"], "id").to_owned();
        // cartons are smaller now, and the two that came held twelve
        let smaller = json!({"name": "carton", "holds": "10", "of": "item"});
        repack(&graph, &scope, "SOAP", &smaller, 2).expect("repacked");
        let back = |id: &str| take_back(&graph, &scope, "SOAP", id, &json!({}), day, 3);
        let first = back(&id).expect("taken back");
        assert_eq!(first["item"]["on_hand"]["quantity"], json!("0"));
        let second = back(&id).expect("the same");
        assert_eq!(first["movement"]["id"], second["movement"]["id"]);
        assert!(back(field(&first["movement"], "id")).is_err());
        assert!(back("nothing").is_err());
        let all = list(&graph, &scope, "SOAP").expect("movements");
        assert_eq!(all["movements"].as_array().map(Vec::len), Some(2));
    }

    #[test]
    fn stock_that_is_gone_cannot_be_taken_back() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let day = "2027-01-05";
        let soap = json!({"code": "SOAP", "name": "Soap", "unit": "item"});
        add(&graph, &scope, &soap, 1).expect("added");
        let moved = |what: &str| {
            let payload = json!({"what": what, "quantity": 5});
            record(&graph, &scope, "SOAP", &payload, day, 1).expect("moved")
        };
        let come = moved("received");
        moved("sold");
        let id = field(&come["movement"], "id").to_owned();
        assert!(take_back(&graph, &scope, "SOAP", &id, &json!({}), day, 2).is_err());
    }
}
