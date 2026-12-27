//! What a Book's settings were before. So far: the money it kept.
//!
//! A Book may change the money it keeps at any time. The change is written down with its rate, and nothing recorded before it is
//! touched. A figure from before the change is turned into the present money when a report shows it, and only there.

use serde_json::Value;
use vimbai_common::Money;
use vimbai_store::read::{field, money};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_CURRENCY_CHANGE};

/// One change of the money a Book keeps.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyChange {
    pub from: String,
    pub to: String,
    /// What one unit of the old money is worth in the new.
    pub rate: Money,
    pub changed_at: String,
    pub reason: String,
    /// The stamps of the last journal entries before the change. What they lead back to was recorded in the old money.
    pub journal_heads: Vec<String>,
}

/// Every change a Book made, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurrencyHistory(Vec<CurrencyChange>);

impl CurrencyHistory {
    pub fn read(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Self, StoreError> {
        let mut rows = Records::new(graph, BOOK_CURRENCY_CHANGE).every(scope)?;
        rows.sort_by_key(|row| row.get("position").and_then(Value::as_u64));
        rows.iter()
            .map(change_of)
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn changes(&self) -> &[CurrencyChange] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The money the Book kept first. `None` when it never changed.
    pub fn first(&self) -> Option<&str> {
        self.0.first().map(|change| change.from.as_str())
    }

    /// The money the Book keeps now. `None` when it never changed.
    pub fn present(&self) -> Option<&str> {
        self.0.last().map(|change| change.to.as_str())
    }

    /// What one unit of a money the Book has kept is worth in the present one, at the rates of the changes since. An empty code is
    /// a record from before changes were kept, so it is in the first money. Money the Book keeps again counts one for one.
    pub fn rate_to_present(&self, code: &str) -> Result<Money, StoreError> {
        let one = Money::from_i64(1);
        let (Some(first), Some(present)) = (self.first(), self.present()) else {
            return Ok(one);
        };
        let code = if code.is_empty() { first } else { code };
        if code == present {
            return Ok(one);
        }
        let left = self.0.iter().rposition(|change| change.from == code);
        let since = left.ok_or_else(|| {
            StoreError::Conflict(format!(
                "This Book has figures in {code} and no record of when it kept that money."
            ))
        })?;
        Ok(self.0[since..]
            .iter()
            .fold(one, |rate, change| rate.times(&change.rate)))
    }
}

fn change_of(row: &Value) -> Result<CurrencyChange, StoreError> {
    let code = |key: &str| match field(row, key) {
        "" => Err(StoreError::Conflict(
            "A change of this Book's money cannot be read, so its figures cannot be shown.".into(),
        )),
        code => Ok(code.to_owned()),
    };
    Ok(CurrencyChange {
        from: code("from_currency")?,
        to: code("to_currency")?,
        rate: money(row, "exchange_rate")?,
        changed_at: field(row, "changed_at").to_owned(),
        reason: field(row, "reason").to_owned(),
        journal_heads: row
            .get("journal_heads")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vimbai_store::fake::MemoryGraph;

    fn history(changes: &[(&str, &str, &str)]) -> CurrencyHistory {
        let graph = MemoryGraph::new();
        let scope = BookScope::new("user-1", "book-1");
        // kept in the wrong order, to be read in the right one
        for (position, (from, to, rate)) in changes.iter().enumerate().rev() {
            let row = json!({"position": position, "from_currency": from, "to_currency": to,
                             "exchange_rate": rate});
            Records::new(&graph, BOOK_CURRENCY_CHANGE)
                .create(&scope, &row)
                .expect("a change");
        }
        CurrencyHistory::read(&graph, &scope).expect("a history")
    }

    fn rate(history: &CurrencyHistory, code: &str) -> String {
        history
            .rate_to_present(code)
            .expect("a rate")
            .to_every_place()
    }

    #[test]
    fn a_figure_is_carried_through_every_change_since() {
        let kept = history(&[("USD", "ZWG", "26.5"), ("ZWG", "ZAR", "0.62")]);
        assert_eq!(rate(&kept, "USD"), "16.43");
        assert_eq!(
            rate(&kept, ""),
            "16.43",
            "an unmarked record is in the first money"
        );
        assert_eq!(rate(&kept, "ZWG"), "0.62");
        assert_eq!(rate(&kept, "ZAR"), "1.00");
        assert!(kept.rate_to_present("EUR").is_err());
        assert_eq!(rate(&history(&[]), "USD"), "1.00");
    }

    #[test]
    fn a_book_that_goes_back_shows_its_first_entries_as_they_were() {
        let kept = history(&[("USD", "ZWG", "26.5"), ("ZWG", "USD", "0.03")]);
        assert_eq!(rate(&kept, "USD"), "1.00");
        assert_eq!(rate(&kept, "ZWG"), "0.03");
    }

    #[test]
    fn a_change_that_cannot_be_read_is_an_error() {
        let graph = MemoryGraph::new();
        let scope = BookScope::new("user-1", "book-1");
        Records::new(&graph, BOOK_CURRENCY_CHANGE)
            .create(&scope, &json!({"position": 0, "to_currency": "ZWG"}))
            .expect("half a change");
        assert!(CurrencyHistory::read(&graph, &scope).is_err());
    }
}
