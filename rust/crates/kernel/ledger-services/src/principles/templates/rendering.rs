//! A template filled with a caller's figures, into a draft: the same inputs always give the same draft, and an input still missing is
//! named rather than filled with zero.

use serde_json::{json, Value};

use crate::principles::templates::parameters::{amount, Input};
use crate::principles::templates::reference::TemplateRef;
use crate::principles::templates::version::EDITION;

#[derive(Clone, Debug, PartialEq)]
pub struct Drafted {
    pub template: TemplateRef,
    pub edition: u32,
    pub lines: Vec<Value>,
    pub unresolved: Vec<&'static str>,
    pub ready: bool,
}

pub fn render(id: &str, inputs: &Value) -> Result<Drafted, String> {
    let template = TemplateRef::bind(id, EDITION)?;
    let body = crate::double_entry::journal_template(id).map_err(|error| error.to_string())?;
    let given = amount(inputs);
    let figure = match &given {
        Input::Given(money) => Value::String(money.to_every_place()),
        _ => Value::Null,
    };
    let lines = body["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|side| {
            let debit = side["debit"].as_bool().unwrap_or(false);
            json!({
                "account_type": side["account_type"],
                "explanation": side["explanation"],
                "debit": if debit { figure.clone() } else { Value::Null },
                "credit": if debit { Value::Null } else { figure.clone() },
            })
        })
        .collect();
    let unresolved = match given {
        Input::Given(_) | Input::NotApplicable => Vec::new(),
        _ => vec!["amount"],
    };
    Ok(Drafted {
        template,
        edition: EDITION,
        lines,
        ready: unresolved.is_empty(),
        unresolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_inputs_give_the_same_draft() {
        let one = render("sale", &json!({"amount": "12.50"})).unwrap();
        let two = render("sale", &json!({"amount": "12.50"})).unwrap();
        assert_eq!(one, two);
        assert!(one.ready);
        assert_eq!(one.lines[0]["debit"], "12.50");
    }
}
