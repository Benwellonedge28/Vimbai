//! A journal line written out for another system: its ids, Book, side, exact amount and currency, and the entry's days. Two lines of ten
//! dollars, one debit and one credit, stay two lines; nothing is netted.

use serde_json::{json, Value};

use crate::model::entry::Entry;

pub fn represent(entry: &Entry) -> Value {
    let lines: Vec<Value> = entry
        .lines
        .iter()
        .map(|one| {
            let (side, amount) = if one.credit.is_zero() { ("debit", &one.debit) } else { ("credit", &one.credit) };
            json!({ "id": one.id.as_str(), "account": one.account.as_str(), "side": side, "amount": amount.to_fixed(6), "currency": one.currency })
        })
        .collect();
    json!({
        "book": entry.scope.book.as_str(),
        "entry": entry.id.as_str(),
        "effective": entry.effective.map(|day| day.to_string()),
        "recorded_at": entry.recorded_at,
        "lines": lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_debit_and_a_credit_of_the_same_amount_stay_two_lines() {
        let one = entry(
            "b",
            "e",
            vec![
                line("L1", "cash", "10", "0"),
                line("L2", "sales", "0", "10"),
            ],
        );
        let out = represent(&one);
        assert_eq!(out["lines"][0]["side"], "debit");
        assert_eq!(out["lines"][1]["side"], "credit");
        assert_eq!(out["lines"][1]["amount"], "10.000000");
        assert_eq!(out["lines"][1]["id"], "L2");
    }
}
