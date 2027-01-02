//! A move an operator can resume, with a receipt that says whether the destination may serve.
//!
//! `docs/architecture/verified-store-cutover.md` is the work package. A move takes the whole source, counts and stamps it
//! kind by kind, writes it into an empty destination a batch at a time while recording how far it has got, and compares
//! the destination with the source three ways before it calls the destination fit to serve: the counts and digests of every
//! kind and the edges, every record by its id, and each Book's trial balance worked out again from the journal lines on
//! both sides. A move that stops part way is taken up again only against the same snapshot of the source and the same
//! destination; anything else is refused, and the destination has to be emptied and the move started again.
//!
//! Nothing here points the engine at the destination. The receipt says whether it may; the operator decides.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_store::dump::{Dump, Manifest};
use vimbai_store::{StoreError, JOURNAL_LINE};

use crate::Store;

/// How many records are written between two notes of how far a move has got.
const BATCH: usize = 100;

/// A store's name with its secrets taken out, so a receipt or a log can be shown to anybody.
///
/// A Postgres name can carry a password as `password=...` or inside a URL as `user:password@`; both are replaced.
pub fn alias(name: &str) -> String {
    let mut shown = String::new();
    for part in name.split(' ') {
        if !shown.is_empty() {
            shown.push(' ');
        }
        match part.split_once('=') {
            Some((key, _)) if key.eq_ignore_ascii_case("password") => {
                shown.push_str(key);
                shown.push_str("=***");
            }
            _ => shown.push_str(part),
        }
    }
    // postgres://user:secret@host/db
    if let Some(scheme) = shown.find("://") {
        let rest = &shown[scheme + 3..];
        if let (Some(colon), Some(at)) = (rest.find(':'), rest.find('@')) {
            if colon < at {
                let hidden = format!("{}:***{}", &rest[..colon], &rest[at..]);
                shown = format!("{}{}", &shown[..scheme + 3], hidden);
            }
        }
    }
    shown
}

/// Each Book's accounts, netted from the journal lines a dump holds: debit less credit, exactly, by Book, account and
/// currency. An amount that cannot be read is named rather than counted as nothing.
pub fn trial_balances(dump: &Dump) -> Result<BTreeMap<String, Money>, String> {
    let mut held: BTreeMap<String, Money> = BTreeMap::new();
    for entry in dump
        .records
        .iter()
        .filter(|entry| entry.kind == JOURNAL_LINE.label)
    {
        let line = &entry.record;
        let text = |key: &str| {
            line.get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let amount = |key: &str| -> Result<Money, String> {
            let written = match line.get(key) {
                None | Some(Value::Null) => return Ok(Money::zero()),
                Some(Value::String(text)) if text.trim().is_empty() => return Ok(Money::zero()),
                Some(Value::String(text)) => text.clone(),
                Some(other) => other.to_string(),
            };
            Money::parse(&written).map_err(|_| {
                format!(
                    "journal line {} has a {key} of {written}, which is not an amount",
                    text("id")
                )
            })
        };
        let net = amount("debit")? - amount("credit")?;
        let key = format!(
            "{} {} {}",
            text("book_id"),
            text("account_number"),
            text("currency")
        );
        let before = held.remove(&key).unwrap_or_else(Money::zero);
        held.insert(key, before + net);
    }
    Ok(held)
}

/// What a comparison of the destination with the source found.
#[derive(Debug, Clone, PartialEq)]
pub struct Verification {
    pub source: Manifest,
    pub arrived: Manifest,
    /// Every difference found, in words; empty when the destination holds exactly what the source held.
    pub differences: Vec<String>,
}

impl Verification {
    pub fn agrees(&self) -> bool {
        self.differences.is_empty()
    }
}

/// Compare what arrived with what was taken: counts and digests kind by kind, every record by its id, and each Book's
/// trial balance. Any one of them disagreeing is a difference, because the others can agree by accident.
pub fn verify(source: &Dump, arrived: &Dump) -> Verification {
    let left = source.manifest();
    let right = arrived.manifest();
    let mut differences = left.differences(&right);
    differences.extend(source.differences(arrived));
    match (trial_balances(source), trial_balances(arrived)) {
        (Ok(before), Ok(after)) => {
            let keys: std::collections::BTreeSet<&String> =
                before.keys().chain(after.keys()).collect();
            for key in keys {
                let was = before.get(key).cloned().unwrap_or_else(Money::zero);
                let now = after.get(key).cloned().unwrap_or_else(Money::zero);
                if was != now {
                    differences.push(format!(
                        "trial balance {key}: {} in the source, {} arrived",
                        was.to_every_place(),
                        now.to_every_place()
                    ));
                }
            }
        }
        (Err(why), _) => differences.push(format!(
            "the source's trial balance cannot be worked out: {why}"
        )),
        (_, Err(why)) => differences.push(format!(
            "the destination's trial balance cannot be worked out: {why}"
        )),
    }
    Verification {
        source: left,
        arrived: right,
        differences,
    }
}

/// What a verified move did, version 1.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedReceipt {
    pub from: String,
    pub to: String,
    pub snapshot: String,
    /// The schema version of each store, where it keeps one.
    pub schemas: (Option<i64>, Option<i64>),
    pub verification: Verification,
    pub resumed: bool,
    pub rehearsed: bool,
    pub written_at: String,
}

impl VerifiedReceipt {
    /// Whether the destination may serve: it holds what the source held, every way it was compared, and this was not a
    /// rehearsal. The operator still decides; a `false` here means the switch is blocked.
    pub fn may_switch(&self) -> bool {
        self.verification.agrees() && !self.rehearsed
    }

    pub fn to_json(&self) -> Value {
        json!({
            "receipt": "vimbai-store-move",
            "format": 1,
            "from": self.from,
            "to": self.to,
            "snapshot": self.snapshot,
            "schemas": {"from": self.schemas.0, "to": self.schemas.1},
            "source": self.verification.source.to_json(),
            "arrived": self.verification.arrived.to_json(),
            "differences": self.verification.differences,
            "resumed": self.resumed,
            "rehearsed": self.rehearsed,
            "may_switch": self.may_switch(),
            "written_at": self.written_at,
        })
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "verified move {}\nfrom: {}\nto: {}\nsnapshot: {}\nschemas: {} to {}\nrecords: {} in the source, {} arrived\nedges: {} in the source, {} arrived\n",
            self.written_at,
            self.from,
            self.to,
            self.snapshot,
            self.schemas.0.map_or("none".to_string(), |version| version.to_string()),
            self.schemas.1.map_or("none".to_string(), |version| version.to_string()),
            self.verification.source.records(),
            self.verification.arrived.records(),
            self.verification.source.edges.count,
            self.verification.arrived.edges.count,
        );
        text.push_str(if self.may_switch() {
            "verdict: the destination holds what the source held, and may serve once you approve it\n"
        } else if self.rehearsed && self.verification.agrees() {
            "verdict: the rehearsal matched; run the move itself before switching\n"
        } else {
            "verdict: the destination does NOT hold what the source held. Do not switch to it.\n"
        });
        for line in &self.verification.differences {
            text.push_str(&format!("  {line}\n"));
        }
        text
    }
}

/// How far a move got.
#[derive(Debug, Clone, PartialEq)]
pub enum Progress {
    Finished(Box<VerifiedReceipt>),
    Stopped { restored: usize, of: usize },
}

/// The note a move keeps of how far it has got.
fn note(from: &str, to: &str, snapshot: &str, restored: usize) -> Value {
    json!({"move": "vimbai-store-move", "format": 1, "from": alias(from), "to": alias(to), "snapshot": snapshot, "restored": restored})
}

fn write_note(path: &Path, value: &Value) -> Result<(), StoreError> {
    let staged = path.with_extension("writing");
    std::fs::write(&staged, value.to_string())
        .and_then(|()| std::fs::rename(&staged, path))
        .map_err(|error| StoreError::Graph(format!("cannot write {}: {error}", path.display())))
}

/// Move `from` into `to`, keeping a note at `state` of how far it has got, and stop after `stop_after` records when asked.
///
/// With no note, the destination has to be empty. With a note, the move is taken up again only if the source still gives
/// the same snapshot and the destination is the one the note names; otherwise it is refused and nothing is written.
pub fn move_verified(
    from: &str,
    to: &str,
    state: &Path,
    stop_after: Option<usize>,
    rehearsed: bool,
) -> Result<Progress, StoreError> {
    crate::refuse_a_frozen_destination(to)?;
    let source = Store::open(from)?;
    let destination = Store::open(to)?;
    crate::refuse_a_destination_that_cannot_hold_it(&source, &destination)?;
    let taken = Dump::everything(source.graph())?;
    let snapshot = taken.manifest().digest();

    let resumed_from = match std::fs::read_to_string(state) {
        Ok(text) => {
            let held: Value = serde_json::from_str(&text).map_err(|_| {
                StoreError::Invalid(format!("{} is not a note this tool wrote", state.display()))
            })?;
            let said = |key: &str| {
                held.get(key)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            if said("to") != alias(to) || said("from") != alias(from) {
                return Err(StoreError::Invalid(format!(
                    "the interrupted move was from {} to {}, not from {} to {}. Nothing was written.",
                    said("from"),
                    said("to"),
                    alias(from),
                    alias(to)
                )));
            }
            if said("snapshot") != snapshot {
                return Err(StoreError::Invalid(
                    "the source has changed since the move was interrupted, so it cannot be taken up where it stopped. \
                     Empty the destination, remove the note, and start the move again. Nothing was written."
                        .into(),
                ));
            }
            Some(held.get("restored").and_then(Value::as_u64).unwrap_or(0) as usize)
        }
        Err(_) => {
            let occupied = !destination.graph().kinds_held()?.is_empty()
                || !destination.graph().all_edges()?.is_empty();
            if occupied {
                return Err(StoreError::Invalid(format!(
                    "{} already holds records and there is no note of an interrupted move into it. Name an empty \
                     destination. Nothing was written.",
                    alias(to)
                )));
            }
            None
        }
    };

    let total = taken.records.len();
    let mut done = resumed_from.unwrap_or(0).min(total);
    write_note(state, &note(from, to, &snapshot, done))?;
    let limit = stop_after
        .map(|stop| done.saturating_add(stop).min(total))
        .unwrap_or(total);
    while done < limit {
        let until = (done + BATCH).min(limit);
        taken.restore_records(destination.graph(), done, until)?;
        done = until;
        write_note(state, &note(from, to, &snapshot, done))?;
    }
    if done < total {
        return Ok(Progress::Stopped {
            restored: done,
            of: total,
        });
    }
    taken.restore_edges(destination.graph())?;
    // a source that took writes while it was copied is not the snapshot the copy was checked against
    let mut verification = verify(&taken, &Dump::everything(destination.graph())?);
    let now = Dump::everything(source.graph())?.manifest().digest();
    if now != snapshot {
        verification.differences.push(
            "the source changed while it was being moved: stop writes to it and move it again into an empty destination"
                .into(),
        );
    }
    let receipt = VerifiedReceipt {
        from: alias(from),
        to: alias(to),
        snapshot,
        schemas: (source.schema_version()?, destination.schema_version()?),
        verification,
        resumed: resumed_from.is_some(),
        rehearsed,
        written_at: crate::now(),
    };
    // the note is kept when the copy does not match, so the operator can see which move it was
    if receipt.verification.agrees() {
        let _ = std::fs::remove_file(state);
    }
    Ok(Progress::Finished(Box::new(receipt)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_never_reaches_a_receipt() {
        assert_eq!(
            alias("postgres:host=db user=vimbai password=hunter2 dbname=books"),
            "postgres:host=db user=vimbai password=*** dbname=books"
        );
        assert_eq!(
            alias("postgres:postgres://vimbai:hunter2@db/books"),
            "postgres:postgres://vimbai:***@db/books"
        );
        assert_eq!(alias("sqlite:/data/books.db"), "sqlite:/data/books.db");
    }
}
