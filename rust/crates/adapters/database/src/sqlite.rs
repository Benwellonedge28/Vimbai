#![forbid(unsafe_code)]
//! The on-device store: SQLite, behind the same semantic doors as every other backend.
//!
//! A laptop or a phone has one user, no server and no DBA. Before this, the device kept its records by rewriting a JSON
//! file: correct, readable, and a whole-file replace on every write, which means the whole Book is in memory and a crash
//! mid-write is survived only by the file rename underneath it. SQLite answers that with a real transaction, an index that
//! answers "this Book's entries" without reading the Book, and a lock that a second writer respects.
//!
//! What it does NOT change is the shape above it. This is `Graph`: it answers the semantic doors and refuses `run`, so
//! every caller in the engine reaches it exactly the way it reaches Neo4j. That refusal is the point of the type - if a
//! caller could hand this store a statement, the semantic trait would be decoration.
//!
//! Exact money survives because a record is stored as the JSON it arrived as, and an amount travels as a string. Nothing
//! here parses a decimal, so nothing here can round one.

use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Map, Value};

use crate::columns::{checked_property, id_of, indexed, now_seq, unquote};
use crate::*;
use crate::{Graph, RecordKind, StoreError};

/// One forward step of the schema, shared with every other backend so the rule about which steps to run is not decided
/// twice. The SQL below is SQLite's own; the decision is `migrations::plan`'s.
pub use crate::migrations::Step;

/// The schema, in order. Append; never edit a step that has shipped.
pub const SCHEMA: &[Step] = &[
    Step {
        name: "0001_records",
        up: "CREATE TABLE IF NOT EXISTS records (
                 kind       TEXT NOT NULL,
                 id         TEXT NOT NULL,
                 book_id    TEXT,
                 user_id    TEXT,
                 created_at TEXT,
                 seq        INTEGER NOT NULL DEFAULT 0,
                 props      TEXT NOT NULL,
                 PRIMARY KEY (kind, id)
             );
             CREATE INDEX IF NOT EXISTS records_book ON records (book_id, kind, created_at DESC);
             CREATE INDEX IF NOT EXISTS records_user ON records (user_id, kind);",
        down: "DROP INDEX IF EXISTS records_user;
               DROP INDEX IF EXISTS records_book;
               DROP TABLE IF EXISTS records;",
    },
    Step {
        name: "0002_edges",
        up: "CREATE TABLE IF NOT EXISTS edges (
                 from_id TEXT NOT NULL,
                 label   TEXT NOT NULL,
                 to_id   TEXT NOT NULL,
                 seq     INTEGER NOT NULL DEFAULT 0,
                 PRIMARY KEY (from_id, label, to_id)
             );
             CREATE INDEX IF NOT EXISTS edges_to ON edges (to_id, label);",
        down: "DROP INDEX IF EXISTS edges_to;
               DROP TABLE IF EXISTS edges;",
    },
    Step {
        name: "0003_journal_predecessor",
        up: "CREATE INDEX IF NOT EXISTS journal_predecessor
             ON records (book_id, json_extract(props, '$.prev_hash')) WHERE kind = 'JournalEntry';",
        down: "DROP INDEX IF EXISTS journal_predecessor;",
    },
    Step {
        name: "0004_journal_posting_identity",
        up: "CREATE INDEX IF NOT EXISTS journal_source_reference
             ON records (book_id, json_extract(props, '$.source_module'), json_extract(props, '$.reference_number')) WHERE kind = 'JournalEntry';
             CREATE INDEX IF NOT EXISTS journal_reversal_original
             ON records (book_id, json_extract(props, '$.reverses_entry_id')) WHERE kind = 'JournalEntry';",
        down: "DROP INDEX IF EXISTS journal_reversal_original;
               DROP INDEX IF EXISTS journal_source_reference;",
    },
];

/// A device's store in one file.
///
/// Doors are `&self`, so the connection lives behind a mutex: SQLite is a single-writer database by design and pretending
/// otherwise is how a device gets corruption. The mutex makes the writers take turns at the door instead of inside SQLite,
/// and WAL mode lets the readers keep reading while one does.
pub struct SqliteGraph {
    held: Mutex<Connection>,
}

impl SqliteGraph {
    /// Open (or create) a store file and bring its schema up to date.
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, StoreError> {
        let connection = Connection::open(path).map_err(graph)?;
        // WAL: a reader is not blocked by a writer, which is what makes the device usable while the worker posts.
        let _: String = connection
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
            .map_err(graph)?;
        connection
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(graph)?;
        connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(graph)?;
        let store = Self {
            held: Mutex::new(connection),
        };
        store.migrate()?;
        Ok(store)
    }

    /// A store in memory, for tests and for the embedded profile.
    pub fn in_memory() -> Result<Self, StoreError> {
        let connection = Connection::open_in_memory().map_err(graph)?;
        let store = Self {
            held: Mutex::new(connection),
        };
        store.migrate()?;
        Ok(store)
    }

    /// The schema version the file reports.
    pub fn version(&self) -> Result<i64, StoreError> {
        let connection = self.lock()?;
        version_of(&connection)
    }

    /// Apply every step the file has not had.
    fn migrate(&self) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        apply(&mut connection)
    }

    /// Undo the last step. Exists for tests and for a release that has to go back.
    pub fn rollback(&self) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        rollback(&mut connection)
    }

    /// Apply the schema again, after a rollback. The pair is what the migration test exercises.
    pub fn reapply(&self) -> Result<(), StoreError> {
        self.migrate()
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, StoreError> {
        self.held.lock().map_err(|_| {
            StoreError::Graph("the device store was left locked by a failed write".into())
        })
    }
}

fn graph(error: rusqlite::Error) -> StoreError {
    StoreError::Graph(format!("the device store: {error}"))
}

fn version_of(connection: &Connection) -> Result<i64, StoreError> {
    let present: Option<i64> = connection
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .map_err(graph)?;
    if present.unwrap_or(0) == 0 {
        return Ok(0);
    }
    let version: Option<i64> = connection
        .query_row("SELECT version FROM schema_version", [], |row| row.get(0))
        .optional()
        .map_err(graph)?;
    Ok(version.unwrap_or(0))
}

/// The version table is machinery rather than a step: a migration that had to create the thing that records migrations
/// would have to be recorded before it could be recorded.
fn ensure_version_table(connection: &Connection) -> Result<(), StoreError> {
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_version (
                 version INTEGER NOT NULL
             );",
        )
        .map_err(graph)
}

fn apply(connection: &mut Connection) -> Result<(), StoreError> {
    ensure_version_table(connection)?;
    let found = version_of(connection)?;
    let Some((from, to)) =
        crate::migrations::decide(found, SCHEMA, crate::migrations::mode_from_env(), "device")?
    else {
        return Ok(());
    };
    for (version, step) in SCHEMA.iter().enumerate().take(to).skip(from) {
        // one transaction per step: a step that fails half way leaves the previous version, not a half-schema
        let transaction = connection.transaction().map_err(graph)?;
        transaction.execute_batch(step.up).map_err(graph)?;
        transaction
            .execute_batch("DELETE FROM schema_version;")
            .map_err(graph)?;
        transaction
            .execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![(version + 1) as i64],
            )
            .map_err(graph)?;
        transaction.commit().map_err(graph)?;
    }
    Ok(())
}

fn rollback(connection: &mut Connection) -> Result<(), StoreError> {
    let version = version_of(connection)? as usize;
    if version == 0 {
        return Ok(());
    }
    let step = &SCHEMA[version - 1];
    let transaction = connection.transaction().map_err(graph)?;
    transaction.execute_batch(step.down).map_err(graph)?;
    transaction.commit().map_err(graph)?;
    // the version is one row, so it is replaced rather than appended: a second row would make "which version is this"
    // depend on row order
    connection
        .execute("DELETE FROM schema_version;", [])
        .map_err(graph)?;
    if version > 1 {
        connection
            .execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![(version - 1) as i64],
            )
            .map_err(graph)?;
    }
    Ok(())
}

fn period_is_closed(
    connection: &Connection,
    scope: &BookScope,
    month: &str,
) -> Result<bool, StoreError> {
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM records
         WHERE kind = ?1 AND book_id = ?2 AND json_extract(props, '$.period') = ?3
           AND (COALESCE(json_extract(props, '$.reopened_on'), '') = ''
                OR json_type(props, '$.reopened_on') <> 'text'))",
            params![CLOSED_PERIOD.label, scope.book_id, month],
            |row| row.get(0),
        )
        .map_err(graph)
}

fn journal_tip(connection: &Connection, scope: &BookScope) -> Result<String, StoreError> {
    let mut statement = connection.prepare("WITH candidates AS (
                 SELECT (json_extract(record.props, '$.entry_hash')) AS stamp
                 FROM records record
                 WHERE record.kind = 'JournalEntry' AND record.book_id = ?1 AND (json_extract(record.props, '$.entry_hash')) <> ''
                   AND NOT EXISTS (SELECT 1 FROM records successor
                       WHERE successor.kind = 'JournalEntry' AND successor.book_id = ?1
                         AND (json_extract(successor.props, '$.prev_hash')) = (json_extract(record.props, '$.entry_hash')))
                 LIMIT 2
             )
             SELECT stamp FROM candidates
             UNION ALL
             SELECT NULL WHERE NOT EXISTS (SELECT 1 FROM candidates)
               AND EXISTS (SELECT 1 FROM records record
                   WHERE record.kind = 'JournalEntry' AND record.book_id = ?1 AND (json_extract(record.props, '$.entry_hash')) <> '')").map_err(graph)?;
    let tips = statement
        .query_map(params![scope.book_id], |row| {
            row.get::<_, Option<String>>(0)
        })
        .map_err(graph)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(graph)?;
    journal_tip_from_candidates(&tips)
}

fn commit_payment(
    transaction: &Connection,
    scope: &BookScope,
    payment: &ExpensePosting,
    kind: RecordKind,
) -> Result<(), StoreError> {
    if kind == PREPAYMENT {
        let reference = crate::read::field(&payment.receipt, "reference_number");
        let mut statement = transaction
            .prepare(
                "SELECT props FROM records WHERE kind = ?1 AND book_id = ?2
             AND trim(json_extract(props, '$.voucher_number')) = trim(?3)",
            )
            .map_err(graph)?;
        let mut rows = statement
            .query(params![CASH_ENTRY.label, scope.book_id, reference])
            .map_err(graph)?;
        while let Some(row) = rows.next().map_err(graph)? {
            let data: String = row.get(0).map_err(graph)?;
            if prepayment_cash_amount(&unquote(&data)?).is_some() {
                return Err(prepayment_cash_reference_in_use());
            }
        }
    }
    if let Some(cash) = &payment.cash {
        let code = crate::read::field(cash, "bank_account");
        let mut statement = transaction
            .prepare(
                "SELECT id, props FROM records WHERE kind = ?1 AND book_id = ?2
             AND json_extract(props, '$.account_code') = ?3 LIMIT 2",
            )
            .map_err(graph)?;
        let accounts = statement
            .query_map(
                params![CASH_BANK_ACCOUNT.label, scope.book_id, code],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .map_err(graph)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(graph)?;
        let [(id, stored)] = accounts.as_slice() else {
            return Err(missing_expense_cash_account());
        };
        let mut account = unquote(stored)?;
        account["current_balance"] = expense_cash_balance(&account, cash, &payment.receipt, kind)?;
        transaction
            .execute(
                "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
                params![
                    account.to_string(),
                    CASH_BANK_ACCOUNT.label,
                    scope.book_id,
                    id
                ],
            )
            .map_err(graph)?;
        insert_one(transaction, CASH_ENTRY.label, cash)?;
        insert_edge(transaction, &scope.user_id, CASH_ENTRY.edge, id_of(cash)?)?;
    }
    insert_one(transaction, kind.label, &payment.receipt)?;
    insert_edge(
        transaction,
        &scope.user_id,
        kind.edge,
        id_of(&payment.receipt)?,
    )
}

fn commit_opening_balance(
    transaction: &Connection,
    scope: &BookScope,
    receipt: &Value,
) -> Result<(), StoreError> {
    let exists: bool = transaction
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM records WHERE kind = ?1 AND book_id = ?2)",
            params![OPENING_BALANCE.label, scope.book_id],
            |row| row.get(0),
        )
        .map_err(graph)?;
    if exists {
        return Err(opening_balance_exists());
    }
    insert_one(transaction, OPENING_BALANCE.label, receipt)?;
    insert_edge(
        transaction,
        &scope.user_id,
        OPENING_BALANCE.edge,
        id_of(receipt)?,
    )
}

fn commit_accrual_reversal(
    transaction: &Connection,
    scope: &BookScope,
    expected: &Value,
    reversal: &Value,
) -> Result<Value, StoreError> {
    let id = id_of(expected)?;
    let mut record =
        owned(transaction, ACCRUAL.label, &scope.book_id, id)?.ok_or_else(accrual_changed)?;
    if &record != expected {
        return Err(accrual_changed());
    }
    record["reversal_entry_id"] = reversal["id"].clone();
    record["reversed_on"] = reversal["entry_date"].clone();
    let updated = transaction
        .execute(
            "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
            params![record.to_string(), ACCRUAL.label, scope.book_id, id],
        )
        .map_err(graph)?;
    if updated != 1 {
        return Err(accrual_changed());
    }
    Ok(record)
}

fn commit_prepayment_release(
    transaction: &Connection,
    scope: &BookScope,
    id: &str,
    period: &str,
    entry: &Value,
    lines: &[Value],
) -> Result<Value, StoreError> {
    let record = owned(transaction, PREPAYMENT.label, &scope.book_id, id)?
        .ok_or_else(prepayment_release_changed)?;
    let updated = apply_prepayment_release(record, period, entry, lines)?;
    let changed = transaction
        .execute(
            "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
            params![updated.to_string(), PREPAYMENT.label, scope.book_id, id],
        )
        .map_err(graph)?;
    if changed != 1 {
        return Err(prepayment_release_changed());
    }
    Ok(updated)
}

fn commit_depreciation(
    transaction: &Connection,
    scope: &BookScope,
    expected: &Value,
    journal_id: &str,
) -> Result<Value, StoreError> {
    let id = id_of(expected)?;
    let mut record = owned(transaction, DEPRECIATION_ENTRY.label, &scope.book_id, id)?
        .ok_or_else(depreciation_changed)?;
    if &record != expected {
        return Err(depreciation_changed());
    }
    let duplicate: bool = transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM records WHERE kind = ?1 AND book_id = ?2 AND id <> ?3
                         AND json_extract(props, '$.asset_id') = ?4 AND json_extract(props, '$.period') = ?5)",
        params![DEPRECIATION_ENTRY.label, scope.book_id, id, read::field(expected, "asset_id"), read::field(expected, "period")],
        |row| row.get(0),
    ).map_err(graph)?;
    if duplicate {
        return Err(duplicate_depreciation());
    }
    record["journal_entry_id"] = json!(journal_id);
    let updated = transaction
        .execute(
            "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
            params![
                record.to_string(),
                DEPRECIATION_ENTRY.label,
                scope.book_id,
                id
            ],
        )
        .map_err(graph)?;
    if updated != 1 {
        return Err(depreciation_changed());
    }
    Ok(record)
}

fn consume_draft(
    transaction: &Connection,
    scope: &BookScope,
    id: &str,
    expected: &Value,
) -> Result<(), StoreError> {
    let mut draft =
        owned(transaction, JOURNAL_DRAFT.label, &scope.book_id, id)?.ok_or_else(draft_changed)?;
    draft["lines"] = Value::Array(children_of(transaction, JOURNAL_DRAFT_LINE, id)?);
    if &draft != expected {
        return Err(draft_changed());
    }
    for line in draft["lines"].as_array().into_iter().flatten() {
        delete_owned(transaction, JOURNAL_DRAFT_LINE, scope, id_of(line)?)?;
    }
    delete_owned(transaction, JOURNAL_DRAFT, scope, id)
}

fn delete_owned(
    transaction: &Connection,
    kind: RecordKind,
    scope: &BookScope,
    id: &str,
) -> Result<(), StoreError> {
    let removed = transaction
        .execute(
            "DELETE FROM records WHERE kind = ?1 AND id = ?2 AND book_id = ?3",
            params![kind.label, id, scope.book_id],
        )
        .map_err(graph)?;
    if removed == 0 {
        return Err(StoreError::NotFound);
    }
    transaction
        .execute(
            "DELETE FROM edges WHERE from_id = ?1 OR to_id = ?1",
            params![id],
        )
        .map_err(graph)?;
    Ok(())
}

fn check_journal_identity(
    transaction: &Connection,
    scope: &BookScope,
    props: &Value,
    children: &[Value],
    unique_reference: bool,
) -> Result<(), StoreError> {
    if let Some((source, reference)) = journal_reference(props, unique_reference) {
        let taken: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM records
                 WHERE kind = 'JournalEntry' AND book_id = ?1
                   AND json_extract(props, '$.source_module') = ?2 AND json_extract(props, '$.reference_number') = ?3)",
            params![scope.book_id, source, reference],
            |row| row.get(0),
        ).map_err(graph)?;
        if taken {
            return Err(journal_reference_taken());
        }
    }
    if let Some(original_id) = journal_reversal(props) {
        let original = owned(
            transaction,
            JOURNAL_ENTRY.label,
            &scope.book_id,
            original_id,
        )?;
        if !original.is_some_and(|entry| crate::read::field(&entry, "status") == "posted") {
            return Err(journal_reversal_original_missing());
        }
        let reversed: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM records
             WHERE kind = 'JournalEntry' AND book_id = ?1 AND json_extract(props, '$.reverses_entry_id') = ?2)",
            params![scope.book_id, original_id],
            |row| row.get(0),
        ).map_err(graph)?;
        if reversed {
            return Err(journal_already_reversed());
        }
        let original_lines = children_of(transaction, JOURNAL_LINE, original_id)?;
        verify_journal_reversal(&scope.book_id, &original_lines, children)?;
    }
    Ok(())
}

impl SqliteGraph {
    fn create_family(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
        child: RecordKind,
        children: Vec<Value>,
        write: FamilyWrite<'_>,
    ) -> Result<Value, StoreError> {
        let mut connection = self.lock()?;
        // ONE transaction: an entry without its lines, or lines that are not postings, is a state a ledger may not exist in
        let predecessor = journal_predecessor(kind, &props);
        let transaction = if predecessor.is_some() {
            // Reserve SQLite's writer before reading, including across separate connections.
            connection.transaction_with_behavior(TransactionBehavior::Immediate)
        } else {
            connection.transaction()
        }
        .map_err(graph)?;
        if let Some(predecessor) = predecessor {
            if let FamilyWrite::Journal {
                unique_reference, ..
            } = write
            {
                if journal_tip(&transaction, scope)? != predecessor {
                    return Err(journal_predecessor_consumed());
                }
                check_journal_identity(&transaction, scope, &props, &children, unique_reference)?;
            }
            if let Some(month) = journal_month(&props) {
                if period_is_closed(&transaction, scope, &month)? {
                    return Err(journal_period_closed(&month));
                }
            }
            let consumed: bool = transaction.query_row(
                "SELECT EXISTS (SELECT 1 FROM records
                 WHERE kind = 'JournalEntry' AND book_id = ?1 AND json_extract(props, '$.prev_hash') = ?2)",
                params![scope.book_id, predecessor],
                |row| row.get(0),
            ).map_err(graph)?;
            if consumed {
                return Err(journal_predecessor_consumed());
            }
        }
        let parent = id_of(&props)?.to_owned();
        if let FamilyWrite::Journal {
            draft: Some(draft), ..
        } = write
        {
            consume_draft(&transaction, scope, &parent, draft)?;
        }
        insert_one(&transaction, kind.label, &props)?;
        insert_edge(&transaction, &scope.user_id, kind.edge, &parent)?;
        for line in &children {
            insert_one(&transaction, child.label, line)?;
            insert_edge(&transaction, &parent, child.edge, id_of(line)?)?;
            if let (Some(account), Some(side)) = (
                line.get("account_number").and_then(Value::as_str),
                line.get("side").and_then(Value::as_str),
            ) {
                if let Some(account_id) = account_id(&transaction, &scope.book_id, account)? {
                    let label = if side == "debit" {
                        "DEBITED"
                    } else {
                        "CREDITED"
                    };
                    insert_edge(&transaction, id_of(line)?, label, &account_id)?;
                }
            }
        }
        if let FamilyWrite::Journal {
            receipt: Some(receipt),
            ..
        } = write
        {
            let saved = match receipt {
                PostingReceipt::Expense(expense) => {
                    commit_payment(&transaction, scope, expense, EXPENSES_JOURNAL)?;
                    expense.receipt.clone()
                }
                PostingReceipt::Prepayment(payment) => {
                    commit_payment(&transaction, scope, payment, PREPAYMENT)?;
                    payment.receipt.clone()
                }
                PostingReceipt::OpeningBalance(opening) => {
                    commit_opening_balance(&transaction, scope, opening)?;
                    opening.clone()
                }
                PostingReceipt::Depreciation(register) => {
                    commit_depreciation(&transaction, scope, register, &parent)?
                }
                PostingReceipt::Accrual(accrual) => {
                    insert_one(&transaction, ACCRUAL.label, accrual)?;
                    insert_edge(&transaction, &scope.user_id, ACCRUAL.edge, id_of(accrual)?)?;
                    accrual.clone()
                }
                PostingReceipt::PrepaymentRelease {
                    prepayment_id,
                    period,
                } => commit_prepayment_release(
                    &transaction,
                    scope,
                    prepayment_id,
                    period,
                    &props,
                    &children,
                )?,
                PostingReceipt::AccrualReversal(accrual) => {
                    commit_accrual_reversal(&transaction, scope, accrual, &props)?
                }
            };
            transaction.commit().map_err(graph)?;
            return Ok(saved);
        }
        transaction.commit().map_err(graph)?;
        let mut answer = props;
        answer["lines"] = Value::Array(children);
        Ok(answer)
    }
}

impl Graph for SqliteGraph {
    fn capabilities(&self) -> crate::Capabilities {
        crate::Capabilities {
            name: "sqlite",
            edges: true,
            transactions: true,
        }
    }
    /// Refused on purpose.
    ///
    /// This store answers the semantic doors and nothing else. Keeping the refusal here means the trait's escape hatch
    /// cannot quietly become this backend's interface: a caller that wants a statement answered would fail loudly here
    /// instead of becoming a Cypher-shaped dependency of a database that has none.
    fn run(&self, _statement: crate::Statement<'_>) -> Result<Vec<Value>, StoreError> {
        Err(StoreError::Graph(
            "the device store answers operations, not statements".into(),
        ))
    }

    fn store_restore_prepayment_register(
        &self,
        scope: &BookScope,
        repair: PrepaymentRegisterRestore,
    ) -> Result<Value, StoreError> {
        let journal_id = id_of(&repair.journal)?;
        let cash_id = id_of(&repair.cash)?;
        let reference = crate::read::field(&repair.receipt, "reference_number");
        let release_prefix = format!("PRE-{reference}-");
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        let mut journal = owned(
            &transaction,
            JOURNAL_ENTRY.label,
            &scope.book_id,
            journal_id,
        )?
        .ok_or_else(prepayment_restore_changed)?;
        journal["lines"] = Value::Array(children_of(&transaction, JOURNAL_LINE, journal_id)?);
        let cash = owned(&transaction, CASH_ENTRY.label, &scope.book_id, cash_id)?
            .ok_or_else(prepayment_restore_changed)?;
        verify_prepayment_restore(&repair, &journal, &cash)?;
        let blocked: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM records WHERE book_id = ?1 AND (
                (kind = 'Prepayment' AND (json_extract(props, '$.reference_number') = ?2
                    OR json_extract(props, '$.journal_entry_id') = ?3 OR json_extract(props, '$.cash_entry_id') = ?4))
                OR (kind = 'JournalEntry' AND (json_extract(props, '$.reverses_entry_id') = ?3
                    OR (json_extract(props, '$.source_module') = 'PrepaymentsJournal'
                        AND substr(json_extract(props, '$.reference_number'), 1, length(?5)) = ?5)))
                OR (kind = 'CashEntry' AND id <> ?4 AND json_extract(props, '$.voucher_number') = ?2
                    AND (json_extract(props, '$.journal_entry_id') = ?3
                        OR json_extract(props, '$.entry_date') = ?6))
            ))",
            params![scope.book_id, reference, journal_id, cash_id, release_prefix,
                crate::read::field(&cash, "entry_date")],
            |row| row.get(0),
        ).map_err(graph)?;
        if blocked {
            return Err(prepayment_restore_changed());
        }
        insert_one(&transaction, PREPAYMENT.label, &repair.receipt)?;
        insert_edge(
            &transaction,
            &scope.user_id,
            PREPAYMENT.edge,
            id_of(&repair.receipt)?,
        )?;
        transaction.commit().map_err(graph)?;
        Ok(repair.receipt)
    }

    fn store_create(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
    ) -> Result<Value, StoreError> {
        let mut connection = self.lock()?;
        if let Some(month) = closes_month(kind, &props) {
            let transaction = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(graph)?;
            if period_is_closed(&transaction, scope, month)? {
                return Err(journal_period_closed(month));
            }
            insert_one(&transaction, kind.label, &props)?;
            insert_edge(&transaction, &scope.user_id, kind.edge, id_of(&props)?)?;
            transaction.commit().map_err(graph)?;
        } else {
            insert_one(&connection, kind.label, &props)?;
            insert_edge(&connection, &scope.user_id, kind.edge, id_of(&props)?)?;
        }
        Ok(props)
    }

    fn store_create_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
        child: RecordKind,
        children: Vec<Value>,
    ) -> Result<Value, StoreError> {
        self.create_family(kind, scope, props, child, children, FamilyWrite::Record)
    }

    fn store_journal_tip(&self, scope: &BookScope) -> Result<String, StoreError> {
        let connection = self.lock()?;
        journal_tip(&connection, scope)
    }

    fn supports_atomic_posting_receipts(&self) -> bool {
        true
    }

    fn store_append_journal(
        &self,
        scope: &BookScope,
        props: Value,
        lines: Vec<Value>,
        unique_reference: bool,
        draft: Option<&Value>,
        receipt: Option<PostingReceipt>,
    ) -> Result<Value, StoreError> {
        self.create_family(
            JOURNAL_ENTRY,
            scope,
            props,
            JOURNAL_LINE,
            lines,
            FamilyWrite::Journal {
                unique_reference,
                draft,
                receipt: receipt.as_ref(),
            },
        )
    }

    fn store_get(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        owned(&connection, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)
    }

    fn store_get_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        child: RecordKind,
    ) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        let mut record =
            owned(&connection, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
        record["lines"] = Value::Array(children_of(&connection, child, id)?);
        Ok(record)
    }

    fn store_list(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        listed(&connection, kind.label, Some(&scope.book_id), limit)
    }

    fn store_list_after(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        after: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        listed_after(&connection, kind.label, &scope.book_id, after, limit)
    }

    fn store_list_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        let mut records = listed(&connection, kind.label, Some(&scope.book_id), limit)?;
        for record in &mut records {
            let parent = record
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            record["lines"] = Value::Array(children_of(&connection, child, &parent)?);
        }
        Ok(records)
    }

    fn store_update(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        patch: Value,
    ) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        let mut record =
            owned(&connection, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
        if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
            for (name, value) in given {
                held.insert(name.clone(), value.clone());
            }
        }
        // an update may not move a record between Books, so the scope columns are written from the stored record
        let (book, user, created) = indexed(&record);
        connection
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        Ok(record)
    }

    fn store_delete(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction().map_err(graph)?;
        delete_owned(&transaction, kind, scope, id)?;
        transaction.commit().map_err(graph)?;
        Ok(())
    }

    fn store_find(
        &self,
        kind: RecordKind,
        property: &str,
        token: &str,
    ) -> Result<Option<Value>, StoreError> {
        let connection = self.lock()?;
        find_by(&connection, kind.label, property, token, None)
    }

    fn store_lines_for_account(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        child: RecordKind,
        account_number: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        let account =
            account_id(&connection, &scope.book_id, account_number)?.ok_or(StoreError::NotFound)?;
        // walked from the account inwards, so the answer does not depend on how many entries the Book holds
        let mut statement = connection
            .prepare(
                "SELECT l.props, p.props
                 FROM edges e
                 JOIN records l ON l.id = e.from_id AND l.kind = ?1
                 JOIN edges own ON own.to_id = l.id AND own.label = ?2
                 JOIN records p ON p.id = own.from_id AND p.kind = ?3
                 WHERE e.to_id = ?4 AND e.label IN ('DEBITED', 'CREDITED') AND l.book_id = ?5
                 ORDER BY json_extract(p.props, '$.entry_date') DESC, l.seq DESC
                 LIMIT ?6",
            )
            .map_err(graph)?;
        let rows = statement
            .query_map(
                params![
                    child.label,
                    child.edge,
                    kind.label,
                    account,
                    scope.book_id,
                    limit as i64
                ],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .map_err(graph)?;
        let mut answer = Vec::new();
        for row in rows {
            let (line, entry) = row.map_err(graph)?;
            let line = unquote(&line)?;
            let entry = unquote(&entry)?;
            answer.push(json!({
                "l": line,
                "entry_id": entry.get("id").cloned().unwrap_or(Value::Null),
                "entry_date": entry.get("entry_date").cloned().unwrap_or(Value::Null),
                "entry_description": entry.get("description").cloned().unwrap_or(Value::Null),
            }));
        }
        Ok(answer)
    }

    fn all_edges(&self) -> Result<Vec<(String, String, String)>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT from_id, label, to_id FROM edges ORDER BY seq, from_id, label, to_id")
            .map_err(graph)?;
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(graph)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(graph)
    }

    fn create_edge(&self, from: &str, label: &str, to: &str) -> Result<(), StoreError> {
        let connection = self.lock()?;
        insert_edge(&connection, from, label, to)
    }

    fn store_create_platform(&self, kind: RecordKind, props: Value) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        // a platform write REPLACES a record with the same id rather than colliding with it. That is not laxity: this door
        // is what a restore and a resumed sync both go through, and a migration that has to be safe to re-run cannot fail
        // on the second attempt because the first one got half way.
        insert_replacing(&connection, kind.label, &props)?;
        Ok(props)
    }

    fn store_get_platform(&self, kind: RecordKind, id: &str) -> Result<Option<Value>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT props FROM records WHERE kind = ?1 AND id = ?2")
            .map_err(graph)?;
        let text: Option<String> = statement
            .query_row(params![kind.label, id], |row| row.get(0))
            .optional()
            .map_err(graph)?;
        text.map(|text| unquote(&text)).transpose()
    }

    fn store_find_platform(
        &self,
        kind: RecordKind,
        property: &str,
        value: &str,
    ) -> Result<Option<Value>, StoreError> {
        let connection = self.lock()?;
        find_by(&connection, kind.label, property, value, None)
    }

    fn store_matching_platform(
        &self,
        kind: RecordKind,
        property: &str,
        value: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        matching_by(&connection, kind.label, property, value, None, limit)
    }

    fn store_list_platform(
        &self,
        kind: RecordKind,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        listed(&connection, kind.label, None, limit)
    }

    fn store_remove_platform(&self, kind: RecordKind, id: &str) -> Result<bool, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction().map_err(graph)?;
        let removed = transaction
            .execute(
                "DELETE FROM records WHERE kind = ?1 AND id = ?2",
                params![kind.label, id],
            )
            .map_err(graph)?;
        transaction
            .execute(
                "DELETE FROM edges WHERE from_id = ?1 OR to_id = ?1",
                params![id],
            )
            .map_err(graph)?;
        transaction.commit().map_err(graph)?;
        Ok(removed > 0)
    }

    fn store_update_platform(
        &self,
        kind: RecordKind,
        id: &str,
        patch: Value,
    ) -> Result<Option<Value>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT props FROM records WHERE kind = ?1 AND id = ?2")
            .map_err(graph)?;
        let text: Option<String> = statement
            .query_row(params![kind.label, id], |row| row.get(0))
            .optional()
            .map_err(graph)?;
        let Some(text) = text else {
            return Ok(None);
        };
        let mut record = unquote(&text)?;
        if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
            for (name, value) in given {
                held.insert(name.clone(), value.clone());
            }
        }
        let (book, user, created) = indexed(&record);
        connection
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        Ok(Some(record))
    }

    fn store_shared_create(
        &self,
        kind: RecordKind,
        book_id: &str,
        props: Value,
    ) -> Result<Value, StoreError> {
        let mut props = props;
        props["book_id"] = json!(book_id);
        self.shared_create(kind, &props)
    }

    fn store_shared_get(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<Value, StoreError> {
        self.shared_get(kind, book_id, id)
    }

    fn store_shared_list(
        &self,
        kind: RecordKind,
        book_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.shared_list(kind, book_id, limit)
    }

    fn store_shared_where(
        &self,
        kind: RecordKind,
        book_id: &str,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        self.shared_where(kind, book_id, property, &value)
    }

    fn store_shared_everywhere(
        &self,
        kind: RecordKind,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        self.shared_everywhere(kind, property, &value)
    }

    fn store_shared_update(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
        patch: Value,
    ) -> Result<Value, StoreError> {
        self.shared_update(kind, book_id, id, patch)
    }

    fn store_shared_delete(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<(), StoreError> {
        self.shared_delete(kind, book_id, id)
    }
}

impl SqliteGraph {
    /// The shared-row doors, opened separately so the trait's defaults are never what this backend answers with.
    ///
    /// They are the same operations as the owned ones minus the owner edge, and a backend that left them to the default
    /// would be answering those callers with a statement - which this store refuses. Keeping them here means the round trip
    /// through `SharedRecords` is native too.
    fn shared_create(&self, kind: RecordKind, props: &Value) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        insert_one(&connection, kind.label, props)?;
        Ok(props.clone())
    }

    fn shared_get(&self, kind: RecordKind, book_id: &str, id: &str) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        owned(&connection, kind.label, book_id, id)?.ok_or(StoreError::NotFound)
    }

    fn shared_list(
        &self,
        kind: RecordKind,
        book_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        listed(&connection, kind.label, Some(book_id), limit)
    }

    fn shared_where(
        &self,
        kind: RecordKind,
        book_id: &str,
        property: &str,
        value: &Value,
    ) -> Result<Vec<Value>, StoreError> {
        let token = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        let connection = self.lock()?;
        matching_by(
            &connection,
            kind.label,
            property,
            &token,
            Some(book_id),
            i64::MAX as usize,
        )
    }

    fn shared_everywhere(
        &self,
        kind: RecordKind,
        property: &str,
        value: &Value,
    ) -> Result<Vec<Value>, StoreError> {
        let token = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        let connection = self.lock()?;
        matching_by(
            &connection,
            kind.label,
            property,
            &token,
            None,
            i64::MAX as usize,
        )
    }

    fn shared_update(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
        patch: Value,
    ) -> Result<Value, StoreError> {
        let connection = self.lock()?;
        let mut record =
            owned(&connection, kind.label, book_id, id)?.ok_or(StoreError::NotFound)?;
        if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
            for (name, value) in given {
                held.insert(name.clone(), value.clone());
            }
        }
        let (book, user, created) = indexed(&record);
        connection
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        Ok(record)
    }

    fn shared_delete(&self, kind: RecordKind, book_id: &str, id: &str) -> Result<(), StoreError> {
        remove_record(self, kind.label, Some(book_id), id)
    }
}

fn remove_record(
    store: &SqliteGraph,
    kind: &str,
    book_id: Option<&str>,
    id: &str,
) -> Result<(), StoreError> {
    let mut connection = store.lock()?;
    let transaction = connection.transaction().map_err(graph)?;
    let removed = transaction
        .execute(
            "DELETE FROM records WHERE kind = ?1 AND id = ?2 AND (?3 IS NULL OR book_id = ?3)",
            params![kind, id, book_id],
        )
        .map_err(graph)?;
    if removed == 0 {
        return Err(StoreError::NotFound);
    }
    transaction
        .execute(
            "DELETE FROM edges WHERE from_id = ?1 OR to_id = ?1",
            params![id],
        )
        .map_err(graph)?;
    transaction.commit().map_err(graph)?;
    Ok(())
}

fn insert_one(connection: &Connection, kind: &str, props: &Value) -> Result<(), StoreError> {
    let (book, user, created) = indexed(props);
    connection
        .execute(
            "INSERT INTO records (kind, id, book_id, user_id, created_at, seq, props)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                kind,
                id_of(props)?,
                book,
                user,
                created,
                // insertion order, so two records stamped in the same second still have a stable order
                now_seq(),
                props.to_string()
            ],
        )
        .map_err(graph)?;
    Ok(())
}

fn insert_replacing(connection: &Connection, kind: &str, props: &Value) -> Result<(), StoreError> {
    let (book, user, created) = indexed(props);
    connection
        .execute(
            "INSERT INTO records (kind, id, book_id, user_id, created_at, seq, props)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (kind, id) DO UPDATE SET
                 book_id = excluded.book_id,
                 user_id = excluded.user_id,
                 created_at = excluded.created_at,
                 props = excluded.props",
            params![
                kind,
                id_of(props)?,
                book,
                user,
                created,
                now_seq(),
                props.to_string()
            ],
        )
        .map_err(graph)?;
    Ok(())
}

fn insert_edge(
    connection: &Connection,
    from: &str,
    label: &str,
    to: &str,
) -> Result<(), StoreError> {
    connection
        .execute(
            "INSERT INTO edges (from_id, label, to_id, seq) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (from_id, label, to_id) DO NOTHING",
            params![from, label, to, now_seq()],
        )
        .map_err(graph)?;
    Ok(())
}

fn owned(
    connection: &Connection,
    kind: &str,
    book_id: &str,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    let mut statement = connection
        .prepare("SELECT props FROM records WHERE kind = ?1 AND id = ?2 AND book_id = ?3")
        .map_err(graph)?;
    let text: Option<String> = statement
        .query_row(params![kind, id, book_id], |row| row.get(0))
        .optional()
        .map_err(graph)?;
    text.map(|text| unquote(&text)).transpose()
}

/// A Book's records after a place, in id order.
///
/// The id lives inside `props`, so the seek reads it out of the JSON rather than needing a column for it: the row's
/// identity is already written, and a second copy of it in a column would be a fact stored twice.
fn listed_after(
    connection: &Connection,
    kind: &str,
    book_id: &str,
    after: &str,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    let mut statement = connection
        .prepare(
            "SELECT props FROM records
             WHERE kind = ?1 AND book_id = ?2 AND json_extract(props, '$.id') > ?3
             ORDER BY json_extract(props, '$.id')
             LIMIT ?4",
        )
        .map_err(graph)?;
    let rows = statement
        .query_map(params![kind, book_id, after, limit as i64], |row| {
            row.get::<_, String>(0)
        })
        .map_err(graph)?;
    let mut answer = Vec::new();
    for row in rows {
        answer.push(unquote(&row.map_err(graph)?)?);
    }
    Ok(answer)
}

fn listed(
    connection: &Connection,
    kind: &str,
    book_id: Option<&str>,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    let mut statement = connection
        .prepare(
            "SELECT props FROM records
             WHERE kind = ?1 AND (?2 IS NULL OR book_id = ?2)
             ORDER BY created_at DESC, seq DESC
             LIMIT ?3",
        )
        .map_err(graph)?;
    let rows = statement
        .query_map(params![kind, book_id, limit as i64], |row| {
            row.get::<_, String>(0)
        })
        .map_err(graph)?;
    let mut answer = Vec::new();
    for row in rows {
        answer.push(unquote(&row.map_err(graph)?)?);
    }
    Ok(answer)
}

fn children_of(
    connection: &Connection,
    child: RecordKind,
    parent: &str,
) -> Result<Vec<Value>, StoreError> {
    let mut statement = connection
        .prepare(
            "SELECT r.props FROM edges e JOIN records r ON r.id = e.to_id AND r.kind = ?1
             WHERE e.from_id = ?2 AND e.label = ?3
             ORDER BY json_extract(r.props, '$.line_no'), r.seq",
        )
        .map_err(graph)?;
    let rows = statement
        .query_map(params![child.label, parent, child.edge], |row| {
            row.get::<_, String>(0)
        })
        .map_err(graph)?;
    let mut answer = Vec::new();
    for row in rows {
        answer.push(unquote(&row.map_err(graph)?)?);
    }
    Ok(answer)
}

fn find_by(
    connection: &Connection,
    kind: &str,
    property: &str,
    value: &str,
    book_id: Option<&str>,
) -> Result<Option<Value>, StoreError> {
    let property = checked_property(property)?;
    let path = format!("$.{property}");
    let mut statement = connection
        .prepare(
            "SELECT props FROM records
             WHERE kind = ?1 AND json_extract(props, ?2) = ?3 AND (?4 IS NULL OR book_id = ?4)
             ORDER BY seq DESC LIMIT 1",
        )
        .map_err(graph)?;
    let text: Option<String> = statement
        .query_row(params![kind, path, value, book_id], |row| row.get(0))
        .optional()
        .map_err(graph)?;
    text.map(|text| unquote(&text)).transpose()
}

fn matching_by(
    connection: &Connection,
    kind: &str,
    property: &str,
    value: &str,
    book_id: Option<&str>,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    let property = checked_property(property)?;
    let path = format!("$.{property}");
    let mut statement = connection
        .prepare(
            "SELECT props FROM records
             WHERE kind = ?1 AND json_extract(props, ?2) = ?3 AND (?4 IS NULL OR book_id = ?4)
             ORDER BY created_at DESC, seq DESC LIMIT ?5",
        )
        .map_err(graph)?;
    let rows = statement
        .query_map(params![kind, path, value, book_id, limit as i64], |row| {
            row.get::<_, String>(0)
        })
        .map_err(graph)?;
    let mut answer = Vec::new();
    for row in rows {
        answer.push(unquote(&row.map_err(graph)?)?);
    }
    Ok(answer)
}

fn account_id(
    connection: &Connection,
    book_id: &str,
    account_number: &str,
) -> Result<Option<String>, StoreError> {
    let mut statement = connection
        .prepare(
            "SELECT id FROM records
             WHERE kind = 'Account' AND book_id = ?1 AND json_extract(props, '$.account_number') = ?2
             LIMIT 1",
        )
        .map_err(graph)?;
    statement
        .query_row(params![book_id, account_number], |row| row.get(0))
        .optional()
        .map_err(graph)
}

/// A record's properties as a map, for the tests and for a caller that wants to read one without a door for it.
pub fn properties(record: &Value) -> Map<String, Value> {
    record.as_object().cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The device store answers the operations and refuses a statement outright.
    ///
    /// A caller outside this crate cannot even ask: `Statement` has no public constructor, so the only way to reach this
    /// door is from inside the store crate itself. The refusal stays because it is the backend's own promise, not the
    /// caller's restraint: a database with no Cypher in it should say so rather than fail obscurely later.
    #[test]
    fn the_device_store_refuses_a_statement() {
        let store = SqliteGraph::in_memory().expect("a store");
        let refused = store
            .run(crate::Statement::new(
                "MATCH (x) RETURN x",
                serde_json::json!({}),
            ))
            .expect_err("the device store read a statement");
        assert!(
            refused.to_string().contains("operations, not statements"),
            "{refused}"
        );
    }
}
