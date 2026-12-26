//! The totals of an invoice, a quote, a receipt or a statement.
//!
//! Every line is rounded for showing, while the totals are worked out from the lines as they are and rounded once at the end.
//! On a long document the lines that are shown can so differ from the total by a cent or two.
//!
//! An id is not made here: the caller sends one, or there is none.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::{read, text};

fn one() -> Money {
    Money::from_i64(1)
}

#[derive(Debug, Clone, Deserialize)]
struct Line {
    #[serde(default)]
    description: Value,
    #[serde(default = "one")]
    quantity: Money,
    #[serde(default)]
    unit_price: Money,
    /// As a part of 1.
    #[serde(default)]
    tax_rate: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Document {
    #[serde(default)]
    line_items: Vec<Line>,
}

/// One document. A line without a quantity is one thing, and a line without a price costs nothing. An amount that cannot be
/// read is refused: until 2026-12-26 its line was billed at nothing.
pub fn document_from_json(payload: &Value) -> Result<Value, String> {
    let document: Document = read(payload)?;
    let (mut subtotal, mut taxes) = (Money::zero(), Money::zero());
    let mut lines = Vec::new();
    for line in &document.line_items {
        let total = line.quantity.times(&line.unit_price);
        let tax = total.times(&line.tax_rate);
        lines.push(json!({
            "description": match &line.description {
                Value::Null => json!(""),
                Value::Number(number) => json!(number.to_string()),
                other => other.clone(),
            },
            "quantity": line.quantity,
            "unit_price": line.unit_price,
            "line_total": text(&total, 2),
            "tax": text(&tax, 2),
        }));
        subtotal = subtotal.plus(&total);
        taxes = taxes.plus(&tax);
    }
    let mut out = Map::new();
    if let Some(id) = payload.get("id") {
        out.insert("id".to_string(), id.clone());
    }
    for field in [
        "company_id",
        "document_type",
        "reference_number",
        "date",
        "company_name",
        "recipient",
        "notes",
        "payment_terms",
    ] {
        out.insert(
            field.to_string(),
            payload.get(field).cloned().unwrap_or_else(|| json!("")),
        );
    }
    out.insert("subtotal".to_string(), text(&subtotal, 2));
    out.insert("tax_total".to_string(), text(&taxes, 2));
    out.insert("grand_total".to_string(), text(&subtotal.plus(&taxes), 2));
    out.insert("line_items".to_string(), Value::Array(lines));
    Ok(Value::Object(out))
}

/// Many documents of one company, whatever company each of them names.
pub fn documents_from_json(payload: &Value) -> Result<Value, String> {
    let documents = payload.get("documents").and_then(Value::as_array);
    let documents = documents.ok_or("documents is required")?;
    let company = payload.get("company_id").cloned().unwrap_or(Value::Null);
    let mut out = Vec::with_capacity(documents.len());
    for document in documents {
        let mut document = document.clone();
        if let Some(fields) = document.as_object_mut() {
            fields.insert("company_id".to_string(), company.clone());
        }
        out.push(document_from_json(&document)?);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tax_is_charged_for_each_line_and_added_up_before_rounding() {
        let out = document_from_json(&json!({
            "company_id": "c-1",
            "line_items": [
                { "description": "A", "quantity": 2, "unit_price": 750, "tax_rate": "0.15" },
                { "description": "B", "quantity": 1, "unit_price": "1200.5" },
            ],
        }))
        .unwrap();
        assert_eq!(out["subtotal"], "2700.50");
        assert_eq!(out["tax_total"], "225.00");
        assert_eq!(out["grand_total"], "2925.50");
        assert_eq!(out["line_items"][0]["line_total"], "1500.00");
        let cent = json!({ "unit_price": "0.014" });
        let small = document_from_json(&json!({ "line_items": [cent, cent, cent] })).unwrap();
        assert_eq!(small["line_items"][0]["line_total"], "0.01");
        assert_eq!(small["grand_total"], "0.04");
    }

    #[test]
    fn a_missing_quantity_is_one_and_a_missing_price_is_nothing() {
        let out = document_from_json(&json!({ "line_items": [{ "description": "Free sample" }] }))
            .unwrap();
        assert_eq!(out["line_items"][0]["quantity"], "1");
        assert_eq!(out["line_items"][0]["line_total"], "0.00");
        assert_eq!(out["grand_total"], "0.00");
    }

    #[test]
    fn a_price_that_cannot_be_read_is_refused_and_a_large_one_is_whole() {
        let bill =
            |price: &str| document_from_json(&json!({ "line_items": [{ "unit_price": price }] }));
        assert!(bill("12O").is_err());
        assert_eq!(
            bill("123456789012345678901.23").unwrap()["grand_total"],
            "123456789012345678901.23"
        );
    }

    #[test]
    fn a_document_has_the_id_it_was_sent_with() {
        let out = document_from_json(&json!({ "company_id": "c-1", "line_items": [] })).unwrap();
        assert!(out.get("id").is_none());
        assert_eq!(
            document_from_json(&json!({ "id": "doc-1" })).unwrap()["id"],
            "doc-1"
        );
    }

    #[test]
    fn a_batch_stamps_every_document_with_its_company() {
        let out = documents_from_json(&json!({
            "company_id": "c-9",
            "documents": [{ "company_id": "wrong", "line_items": [] }, { "line_items": [] }],
        }))
        .unwrap();
        assert_eq!(out[0]["company_id"], "c-9");
        assert_eq!(out[1]["company_id"], "c-9");
        assert!(documents_from_json(&json!({})).is_err());
    }
}
