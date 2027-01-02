//! Format 1 for the journal as Accounting stores it: the facts of a stored entry read into an `Entry` and committed after the stamp
//! before it. Accounting keeps supplying the facts; which facts are committed is decided here (OVL-212).
//!
//! The stored journal is ordered by its links, so its entries are committed at sequence 0: the predecessor fixes the place. An entry
//! written under format 1 says so in `hash_format` and names its Book in `ledger_book`. Its lines are in the Book's own money, which is
//! committed as no code, unless the entry says `recorded_in`, money the Book used to keep, or a `currency` of its own. Each line's
//! identity is its place in the entry, counted from 1. A stored entry with no day keeps none, as Accounting allows today. The time it
//! was recorded is set by the store after the stamp is taken, so it is committed as empty.

use std::collections::BTreeMap;

use serde_json::Value;
use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;

use crate::canonicalisation::Purpose;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::{AccountId, BookId, EntryId, LineId, OperationId};
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::entry_commitment::commit_entry;
use crate::model::entry::Entry;
use crate::model::line::Line;

pub const FORMAT_FIELD: &str = "hash_format";
pub const FORMAT_ONE: &str = "1";
pub const BOOK_FIELD: &str = "ledger_book";

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/// True when the stored entry says it was committed under format 1.
pub fn is_format_one(stored: &Value) -> bool {
    text(stored, FORMAT_FIELD) == FORMAT_ONE
}

fn amount(value: &Value, key: &str) -> Result<Money, LedgerError> {
    let said = match value.get(key) {
        Some(Value::String(text)) => text.clone(),
        _ => String::new(),
    };
    // an amount that cannot be read is damage, never zero; an exponent or stray space is not an amount the ledger writes
    if !crate::monetary::amount_validation::is_plain_decimal(&said) {
        return Err(LedgerError::Unreadable {
            what: "an amount in six places",
            said: key.to_owned(),
        });
    }
    Money::parse(&said).map_err(|_| LedgerError::Unreadable {
        what: "an amount in six places",
        said: key.to_owned(),
    })
}

/// The facts of a stored entry, with its lines in the order recorded.
pub fn entry_from_stored(stored: &Value) -> Result<Entry, LedgerError> {
    let id = text(stored, "id");
    let day = text(stored, "entry_date").split('T').next().unwrap_or("");
    let currency = match text(stored, "recorded_in") {
        "" => text(stored, "currency"),
        earlier => earlier,
    };
    let mut lines: Vec<&Value> = stored
        .get("lines")
        .and_then(Value::as_array)
        .map(|all| all.iter().collect())
        .unwrap_or_default();
    lines.sort_by_key(|line| line.get("line_no").and_then(Value::as_u64));
    let mut built = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        built.push(Line {
            id: LineId::new(&(at + 1).to_string())?,
            account: AccountId::new(text(line, "account_number"))?,
            debit: amount(line, "debit")?,
            credit: amount(line, "credit")?,
            currency: currency.to_owned(),
            description: Some(text(line, "description").to_owned()),
            dimensions: BTreeMap::new(),
        });
    }
    Ok(Entry {
        id: EntryId::new(id)?,
        operation: OperationId::new(&format!("journal:{id}"))?,
        scope: LedgerScope::book(BookId::new(text(stored, BOOK_FIELD))?),
        effective: match day {
            "" => None,
            said => Some(read_date(said).map_err(|_| LedgerError::Unreadable {
                what: "a day",
                said: said.to_owned(),
            })?),
        },
        // the store sets the recording time as it writes, after the stamp is taken, so it is not committed here
        recorded_at: String::new(),
        description: Some(text(stored, "description").to_owned()),
        reference: Some(text(stored, "reference_number").to_owned()),
        source_module: text(stored, "source_module").to_owned(),
        status: text(stored, "status").to_owned(),
        reverses: match text(stored, "reverses_entry_id") {
            "" => None,
            original => Some(EntryId::new(original)?),
        },
        policy_revision: 0,
        lines: built,
    })
}

/// The ledger's own rules on a stored entry before it is stamped: at least two lines, each a debit or a credit above zero within six
/// places, balanced in each money, and the Book named. Lines in the Book's own money carry no code, and count as one money. Accounting
/// keeps its own checks for the words it shows; these are the rules the ledger holds every writer to.
pub fn check_stored(stored: &Value) -> Result<(), LedgerError> {
    let entry = entry_from_stored(stored)?;
    let mut named = entry.clone();
    for line in &mut named.lines {
        if line.currency.is_empty() {
            // the Book's own money, which the check only needs to tell apart from any other
            line.currency = "XXX".to_owned();
        }
    }
    crate::invariants::double_entry::line_structure::check(&named)?;
    if named.lines.len() < 2 {
        return Err(LedgerError::TooFewLines);
    }
    crate::invariants::double_entry::balance::check(&named).map_err(|error| match error {
        LedgerError::Unbalanced { currency } if currency == "XXX" => LedgerError::Unbalanced {
            currency: "the Book's own money".to_owned(),
        },
        other => other,
    })
}

fn predecessor(hex_text: &str) -> Result<Digest, LedgerError> {
    let raw = hex::decode(hex_text).map_err(|_| LedgerError::Unreadable {
        what: "a stamp",
        said: hex_text.to_owned(),
    })?;
    let bytes: [u8; 32] = raw.try_into().map_err(|_| LedgerError::Unreadable {
        what: "a 32-byte stamp",
        said: hex_text.to_owned(),
    })?;
    Ok(Digest {
        purpose_code: Purpose::Journal.code(),
        bytes,
    })
}

/// The format 1 stamp of a stored entry after the stamp before it, as 64 hexadecimal characters.
pub fn stamp_stored(prev_hash: &str, stored: &Value) -> Result<String, LedgerError> {
    let entry = entry_from_stored(stored)?;
    let lines = entry.lines.len() as u64 + 1;
    let mut budget = WorkBudget::new(WorkCost {
        work: 10_000 * lines,
        bytes: 1_000_000 * lines,
    });
    Ok(
        commit_entry(&entry, 0, predecessor(prev_hash)?, &mut budget)?
            .digest
            .hex(),
    )
}

/// The one door for an entry a Book stores: the entry is for this Book, it holds to the ledger's line and balance rules, a reversal is
/// the whole mirror of the entry it takes back, and only then is it stamped after the stamp before it. `original` is the stored entry
/// a reversal takes back, as read from this Book; an original older than format 1 carries no Book of its own and is this Book's.
pub fn admit_stored(
    book: &str,
    stored: &Value,
    original: Option<&Value>,
    prev_hash: &str,
) -> Result<String, LedgerError> {
    let entry = entry_from_stored(stored)?;
    LedgerScope::book(BookId::new(book)?).require(&entry.scope)?;
    check_stored(stored)?;
    if let Some(named) = &entry.reverses {
        let Some(original) = original else {
            return Err(LedgerError::UnknownOriginal {
                entry: named.to_string(),
            });
        };
        let mut read = exact(original);
        if text(&read, BOOK_FIELD).is_empty() {
            read[BOOK_FIELD] = Value::String(book.to_owned());
        }
        let taken_back = entry_from_stored(&read)?;
        crate::corrections::reversal::check_full_reversal(&entry, &[taken_back])?;
    }
    stamp_stored(prev_hash, stored)
}

/// A stored entry with any amount written as a JSON number turned into its decimal text, as the oldest entries keep them. A number
/// with more places than six is still refused when it is read.
fn exact(stored: &Value) -> Value {
    let mut copy = stored.clone();
    if let Some(lines) = copy.get_mut("lines").and_then(Value::as_array_mut) {
        for line in lines {
            for key in ["debit", "credit"] {
                if let Some(Value::Number(number)) = line.get(key) {
                    let said = number.to_string();
                    line[key] = Value::String(said);
                }
            }
        }
    }
    copy
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stored() -> Value {
        json!({
            "id": "e-1", "entry_date": "2027-01-01", "created_at": "2027-01-01T09:00:00Z", "description": "Groceries",
            "reference_number": "", "source_module": "Manual", "status": "posted", "hash_format": "1", "ledger_book": "book-1",
            "currency": "USD",
            "lines": [
                {"account_number": "1000", "debit": "25.000000", "credit": "0.000000", "description": "", "line_no": 1},
                {"account_number": "4000", "debit": "0.000000", "credit": "25.000000", "description": "", "line_no": 2},
            ],
        })
    }

    #[test]
    fn the_ledger_checks_a_stored_entry_before_it_is_stamped() {
        assert!(check_stored(&stored()).is_ok());
        let mut lopsided = stored();
        lopsided["lines"][1]["credit"] = json!("24.990000");
        assert!(matches!(
            check_stored(&lopsided),
            Err(LedgerError::Unbalanced { .. })
        ));
        let mut long = stored();
        long["lines"][0]["debit"] = json!("25.0000001");
        long["lines"][1]["credit"] = json!("25.0000001");
        assert!(matches!(
            check_stored(&long),
            Err(LedgerError::TooManyPlaces { .. })
        ));
        let mut one = stored();
        one["lines"].as_array_mut().expect("lines").pop();
        assert!(check_stored(&one).is_err());
        let mut nobody = stored();
        nobody["ledger_book"] = json!("");
        assert!(check_stored(&nobody).is_err());
        let mut disguised = stored();
        disguised["lines"][0]["debit"] = json!("2.5e1");
        disguised["lines"][1]["credit"] = json!(" 25");
        assert!(check_stored(&disguised).is_err());
    }

    #[test]
    fn a_stored_entry_stamps_the_same_every_time_and_differently_when_any_fact_changes() {
        let zero = "0".repeat(64);
        let first = stamp_stored(&zero, &stored()).expect("a stamp");
        assert_eq!(first.len(), 64);
        assert_eq!(first, stamp_stored(&zero, &stored()).expect("a stamp"));
        for (key, value) in [
            ("ledger_book", json!("book-2")),
            ("currency", json!("EUR")),
            ("status", json!("draft")),
        ] {
            let mut changed = stored();
            changed[key] = value;
            assert_ne!(
                first,
                stamp_stored(&zero, &changed).expect("a stamp"),
                "{key}"
            );
        }
        let mut edited = stored();
        edited["lines"][0]["account_number"] = json!("1010");
        assert_ne!(first, stamp_stored(&zero, &edited).expect("a stamp"));
        let mut damaged = stored();
        damaged["lines"][0]["debit"] = json!("lots");
        assert!(stamp_stored(&zero, &damaged).is_err());
        assert!(stamp_stored("not hex", &stored()).is_err());
    }

    fn reversal_of(original: &Value) -> Value {
        let mut back = original.clone();
        back["id"] = json!("e-2");
        back["reverses_entry_id"] = json!("e-1");
        for line in back["lines"].as_array_mut().unwrap() {
            let (debit, credit) = (line["debit"].clone(), line["credit"].clone());
            line["debit"] = credit;
            line["credit"] = debit;
        }
        back
    }

    #[test]
    fn the_door_for_a_stored_entry_checks_its_book_its_balance_and_a_whole_reversal_before_it_stamps(
    ) {
        let tip = "ab".repeat(32);
        let entry = stored();
        assert_eq!(
            admit_stored("book-1", &entry, None, &tip).unwrap(),
            stamp_stored(&tip, &entry).unwrap()
        );
        assert!(matches!(
            admit_stored("book-2", &entry, None, &tip),
            Err(LedgerError::ScopeMismatch { .. })
        ));

        let back = reversal_of(&entry);
        assert!(admit_stored("book-1", &back, Some(&entry), &tip).is_ok());
        assert!(matches!(
            admit_stored("book-1", &back, None, &tip),
            Err(LedgerError::UnknownOriginal { .. })
        ));
        // half a reversal is not a reversal
        let mut half = back.clone();
        for line in half["lines"].as_array_mut().unwrap() {
            for key in ["debit", "credit"] {
                if line[key] == json!("25.000000") {
                    line[key] = json!("12.500000");
                }
            }
        }
        assert!(matches!(
            admit_stored("book-1", &half, Some(&entry), &tip),
            Err(LedgerError::PartialReversalUnsupported | LedgerError::ReversalMismatch(_))
        ));
        // the same amounts on other accounts are not the mirror
        let mut elsewhere = back.clone();
        elsewhere["lines"][0]["account_number"] = json!("1100");
        assert!(admit_stored("book-1", &elsewhere, Some(&entry), &tip).is_err());
        // an original from before format 1 names no Book and keeps its amounts as numbers
        let mut older = entry.clone();
        older.as_object_mut().unwrap().remove("ledger_book");
        older["lines"][0]["debit"] = json!(25);
        older["lines"][1]["credit"] = json!(25);
        older["lines"][0]["credit"] = json!(0);
        older["lines"][1]["debit"] = json!(0);
        assert!(admit_stored("book-1", &back, Some(&older), &tip).is_ok());
    }
}
