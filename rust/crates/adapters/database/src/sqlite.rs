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
use crate::journal_security::{
    approval_already_used, evidence_already_used, evidence_changed, require_protected_path,
    security_authority_head_id, verify_approval_consumption, JournalSecurityGuard,
};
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
    Step {
        name: "0005_offline_journal_outbox",
        up: "CREATE INDEX IF NOT EXISTS offline_outbox_device
            ON records (book_id, user_id, json_extract(props, '$.device_id'), json_extract(props, '$.lease_digest'),
                length(props -> '$.sequence'), props -> '$.sequence', id)
            WHERE kind = 'OfflineJournalPending' AND json_extract(props, '$.status') = 'provisional';",
        down: "DROP INDEX IF EXISTS offline_outbox_device;",
    },
    Step {
        name: "0006_protected_ledger_by_book",
        up: "CREATE INDEX IF NOT EXISTS protected_ledger_by_book ON records (kind, book_id, id);",
        down: "DROP INDEX IF EXISTS protected_ledger_by_book;",
    },
    // people were written under `Account`, the label a ledger account has too; a person belongs to no Book
    Step {
        name: "0007_people_apart",
        up: "UPDATE records SET kind = 'Person' WHERE kind = 'Account' AND (book_id IS NULL OR book_id = '');",
        down: "UPDATE records SET kind = 'Account' WHERE kind = 'Person';",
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

    /// Finish an offline recovery file before its standalone database file is published.
    pub fn finish_isolated_recovery(&self) -> Result<(), StoreError> {
        let connection = self.lock()?;
        let integrity: String = connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .map_err(graph)?;
        let busy: i64 = connection
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .map_err(graph)?;
        if integrity != "ok" || busy != 0 {
            return Err(StoreError::Conflict(
                "recovered SQLite ledger failed integrity or checkpoint verification".into(),
            ));
        }
        let mode: String = connection
            .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
            .map_err(graph)?;
        if !mode.eq_ignore_ascii_case("delete") {
            return Err(StoreError::Conflict(
                "recovered SQLite ledger still depends on a WAL sidecar".into(),
            ));
        }
        Ok(())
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

/// Whether this very period is closed.
fn period_is_closed(
    connection: &Connection,
    scope: &BookScope,
    period: &str,
) -> Result<bool, StoreError> {
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM records
         WHERE kind = ?1 AND book_id = ?2 AND json_extract(props, '$.period') = ?3
           AND (COALESCE(json_extract(props, '$.reopened_on'), '') = ''
                OR json_type(props, '$.reopened_on') <> 'text'))",
            params![CLOSED_PERIOD.label, scope.book_id, period],
            |row| row.get(0),
        )
        .map_err(graph)
}

/// How many close records this period has, reopened or not.
fn close_history_of(
    connection: &Connection,
    scope: &BookScope,
    period: &str,
) -> Result<i64, StoreError> {
    connection
        .query_row(
            "SELECT COUNT(*) FROM records
         WHERE kind = ?1 AND book_id = ?2 AND json_extract(props, '$.period') = ?3",
            params![CLOSED_PERIOD.label, scope.book_id, period],
            |row| row.get(0),
        )
        .map_err(graph)
}

/// The closed period a day is in: a whole month, or a period from day to day.
fn closed_period_on(
    connection: &Connection,
    scope: &BookScope,
    day: &str,
) -> Result<Option<String>, StoreError> {
    connection
        .query_row(
            "SELECT json_extract(props, '$.period') FROM records
         WHERE kind = ?1 AND book_id = ?2
           AND (json_extract(props, '$.period') = substr(?3, 1, 7)
                OR (length(json_extract(props, '$.period')) = 21
                    AND substr(json_extract(props, '$.period'), 1, 10) <= ?3
                    AND substr(json_extract(props, '$.period'), 12, 10) >= ?3))
           AND (COALESCE(json_extract(props, '$.reopened_on'), '') = ''
                OR json_type(props, '$.reopened_on') <> 'text')
         LIMIT 1",
            params![CLOSED_PERIOD.label, scope.book_id, day],
            |row| row.get(0),
        )
        .optional()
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

fn journal_security_row(
    transaction: &Connection,
    kind: &str,
    book_id: Option<&str>,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    let row: Option<String> = transaction
        .query_row(
            "SELECT props FROM records WHERE kind = ?1 AND id = ?2 AND book_id IS ?3",
            params![kind, id, book_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(graph)?;
    row.map(|text| unquote(&text)).transpose()
}

fn read_protected_report(
    transaction: &Connection,
    scope: &BookScope,
    read: crate::protected_reporting::ReportRead<'_>,
) -> Result<Vec<(String, Value)>, StoreError> {
    let (probe, bytes) = read.budget.probes()?;
    let selection = read.selection()?;
    let [first, second, third, fourth] = selection.kinds;
    let limit = if selection.latest { 1 } else { probe };
    let rows = {
        let ordering = if selection.latest {
            "ORDER BY json_extract(props, '$.statement_date') DESC, json_extract(props, '$.created_at') DESC, id DESC"
        } else {
            ""
        };
        let sql = format!(
            "WITH bounded AS (
                SELECT kind, props FROM records
                WHERE book_id = ?1 AND kind IN (?2, ?3, ?4, ?5)
                  AND (?6 IS NULL OR json_extract(props, '$.bank_account_number') = ?6)
                  AND (?7 IS NULL OR json_extract(props, '$.statement_date') >= ?7)
                  AND (?8 IS NULL OR json_extract(props, '$.statement_date') <= ?8)
                {ordering} LIMIT ?9
             )
             SELECT kind, CASE WHEN sum(length(CAST(props AS BLOB))) OVER () <= ?10
                THEN props END FROM bounded"
        );
        let mut statement = transaction.prepare(&sql).map_err(graph)?;
        let rows = statement
            .query_map(
                params![
                    scope.book_id,
                    first,
                    second,
                    third,
                    fourth,
                    selection.account,
                    selection.from,
                    selection.until,
                    limit,
                    bytes
                ],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
            )
            .map_err(graph)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(graph)?
    };
    read.budget.require_complete(&rows)?;
    let rows = rows
        .into_iter()
        .map(|(kind, props)| {
            let props = props
                .ok_or_else(|| StoreError::Conflict("report snapshot is incomplete".into()))?;
            Ok((kind, unquote(&props)?))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    Ok(rows)
}

fn lock_journal_security(
    transaction: &Connection,
    scope: &BookScope,
    guard: Option<&JournalSecurityGuard>,
) -> Result<(), StoreError> {
    let id = security_authority_head_id(&scope.book_id);
    let authority = owned(
        transaction,
        crate::SECURITY_AUTHORITY.label,
        &scope.book_id,
        &id,
    )?;
    require_protected_path(scope, authority, guard)?;
    if let Some(admission) = guard.and_then(JournalSecurityGuard::admission) {
        for fence in admission.records() {
            fence.require_current(journal_security_row(
                transaction,
                fence.kind().label,
                fence.book_id(),
                fence.id(),
            )?)?;
        }
    }
    Ok(())
}

fn check_journal_identity(
    transaction: &Connection,
    scope: &BookScope,
    props: &Value,
    children: &[Value],
    unique_reference: bool,
    security: Option<&JournalSecurityGuard>,
) -> Result<(), StoreError> {
    if let Some(guard) = security {
        guard.require_journal_effect(props)?;
    }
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
        let original = original
            .filter(|entry| crate::read::field(entry, "status") == "posted")
            .ok_or_else(journal_reversal_original_missing)?;
        if let Some(guard) = security {
            guard.require_reversal_original(&original)?;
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
        let transaction = if kind == JOURNAL_ENTRY {
            // Reserve SQLite's writer before reading, including across separate connections.
            connection.transaction_with_behavior(TransactionBehavior::Immediate)
        } else {
            connection.transaction()
        }
        .map_err(graph)?;
        if let Some(predecessor) = predecessor {
            if let FamilyWrite::Journal {
                unique_reference,
                security,
                ..
            } = write
            {
                if journal_tip(&transaction, scope)? != predecessor {
                    return Err(journal_predecessor_consumed());
                }
                check_journal_identity(
                    &transaction,
                    scope,
                    &props,
                    &children,
                    unique_reference,
                    security,
                )?;
            }
            if let Some(day) = journal_day(&props) {
                if let Some(period) = closed_period_on(&transaction, scope, day)? {
                    return Err(journal_period_closed(&period));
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
        if kind == JOURNAL_ENTRY {
            let guard = match write {
                FamilyWrite::Journal { security, .. } => security,
                FamilyWrite::Record => None,
            };
            lock_journal_security(&transaction, scope, guard)?;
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
        if let FamilyWrite::Journal {
            security: Some(security),
            ..
        } = write
        {
            let reviewer_deadline =
                crate::journal_review::lock_hosted_review(scope, security, |kind, book, id| {
                    journal_security_row(&transaction, kind, book, id)
                })?;
            if let Some(consumed) = security.approval_consumption(&props) {
                let id = id_of(&consumed)?;
                if owned(
                    &transaction,
                    crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                    &scope.book_id,
                    id,
                )?
                .is_some()
                {
                    return Err(approval_already_used());
                }
                insert_one(
                    &transaction,
                    crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                    &consumed,
                )?;
                insert_edge(
                    &transaction,
                    &scope.user_id,
                    crate::JOURNAL_APPROVAL_CONSUMPTION.edge,
                    id,
                )?;
            }
            let evidence = security.evidence(&props)?;
            if let Some(delegation) = security.delegation() {
                let delegated =
                    delegation.plan(&props, &evidence, security.checked_now()?, |kind, id| {
                        journal_security_row(&transaction, kind.label, Some(&scope.book_id), id)
                    })?;
                for counter in delegated.counters {
                    insert_replacing(
                        &transaction,
                        crate::DELEGATION_QUOTA_COUNTER.label,
                        &counter,
                    )?;
                }
                insert_one(
                    &transaction,
                    crate::DELEGATION_USE_RECEIPT.label,
                    &delegated.receipt,
                )?;
                insert_edge(
                    &transaction,
                    &scope.user_id,
                    crate::DELEGATION_USE_RECEIPT.edge,
                    id_of(&delegated.receipt)?,
                )?;
            }
            if let Some(confirmation) = security.offline_confirmation() {
                let (receipt, head) =
                    confirmation.plan(scope, &props, &evidence, |kind, book, id| {
                        journal_security_row(&transaction, kind, book, id)
                    })?;
                insert_one(&transaction, crate::OFFLINE_CONFIRMATION.label, &receipt)?;
                insert_edge(
                    &transaction,
                    &scope.user_id,
                    crate::OFFLINE_CONFIRMATION.edge,
                    id_of(&receipt)?,
                )?;
                insert_replacing(&transaction, crate::OFFLINE_CONFIRMATION_HEAD.label, &head)?;
                insert_edge(
                    &transaction,
                    &scope.user_id,
                    crate::OFFLINE_CONFIRMATION_HEAD.edge,
                    id_of(&head)?,
                )?;
            }
            let evidence_id = id_of(&evidence)?;
            if owned(
                &transaction,
                crate::JOURNAL_SECURITY_EVIDENCE.label,
                &scope.book_id,
                evidence_id,
            )?
            .is_some()
            {
                return Err(evidence_already_used());
            }
            insert_one(
                &transaction,
                crate::JOURNAL_SECURITY_EVIDENCE.label,
                &evidence,
            )?;
            insert_edge(
                &transaction,
                &scope.user_id,
                crate::JOURNAL_SECURITY_EVIDENCE.edge,
                evidence_id,
            )?;
            crate::journal_review::require_current_deadline(security, reviewer_deadline)?;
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
        crate::authority_records::reject_mutation(kind)?;
        crate::protected_period::reject_evidence_mutation(kind)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        crate::offline_journal::reject_mutation(kind)?;
        crate::offline_confirmation::reject_mutation(kind)?;
        crate::replica_receipt::reject_mutation(kind)?;
        crate::delegation_usage::reject_mutation(kind)?;
        let mut connection = self.lock()?;
        if matches!(kind, JOURNAL_ENTRY | crate::BANK_RECONCILIATION) {
            let transaction = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(graph)?;
            lock_journal_security(&transaction, scope, None)?;
            insert_one(&transaction, kind.label, &props)?;
            insert_edge(&transaction, &scope.user_id, kind.edge, id_of(&props)?)?;
            transaction.commit().map_err(graph)?;
        } else if kind == CLOSED_PERIOD {
            let transaction = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(graph)?;
            lock_journal_security(&transaction, scope, None)?;
            if let Some(period) = closes_period(kind, &props) {
                if period_is_closed(&transaction, scope, period)? {
                    return Err(journal_period_closed(period));
                }
                if let Some(seen) = close_history_seen(&props) {
                    if close_history_of(&transaction, scope, period)? != seen {
                        return Err(close_history_changed(period));
                    }
                }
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
        for candidate in [kind, child] {
            crate::authority_records::reject_mutation(candidate)?;
            crate::protected_period::reject_family_write(candidate)?;
            crate::protected_reconciliation::reject_family_write(candidate)?;
            crate::device_quarantine::reject_mutation(candidate)?;
            crate::offline_journal::reject_mutation(candidate)?;
            crate::offline_confirmation::reject_mutation(candidate)?;
            crate::replica_receipt::reject_mutation(candidate)?;
            crate::delegation_usage::reject_mutation(candidate)?;
        }
        self.create_family(kind, scope, props, child, children, FamilyWrite::Record)
    }

    fn store_journal_tip(&self, scope: &BookScope) -> Result<String, StoreError> {
        let connection = self.lock()?;
        journal_tip(&connection, scope)
    }

    fn supports_atomic_posting_receipts(&self) -> bool {
        true
    }

    fn store_journal_protection_exists(&self, book_id: &str) -> Result<bool, StoreError> {
        let scope = crate::BookScope::new("", book_id);
        let id = crate::journal_security::security_authority_head_id(book_id);
        match self.store_get(crate::SECURITY_AUTHORITY, &scope, &id) {
            Ok(_) => Ok(true),
            Err(StoreError::NotFound) => Ok(false),
            Err(error) => Err(error),
        }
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
                security: None,
            },
        )
    }

    fn store_save_protected_reconciliation(
        &self,
        scope: &BookScope,
        write: crate::protected_reconciliation::ReconciliationWrite<'_>,
        calculate: &mut crate::protected_reconciliation::CalculateReconciliation<'_>,
    ) -> Result<Value, StoreError> {
        write.require_command(scope)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(write.security))?;
        let kind = crate::BANK_RECONCILIATION;
        let evidence_kind = crate::RECONCILIATION_SECURITY_EVIDENCE;
        if let Some(evidence) = owned(
            &transaction,
            evidence_kind.label,
            &scope.book_id,
            write.security.evidence_id(),
        )? {
            let record = owned(
                &transaction,
                kind.label,
                &scope.book_id,
                crate::read::field(&evidence, "reconciliation_id"),
            )?
            .ok_or_else(crate::journal_security::evidence_changed)?;
            return write.replay(scope, &evidence, record);
        }
        let rows = read_protected_report(&transaction, scope, write.snapshot)?;
        let (record, evidence) = write.records(scope, calculate(rows)?)?;
        insert_one(&transaction, kind.label, &record)?;
        insert_edge(&transaction, &scope.user_id, kind.edge, id_of(&record)?)?;
        insert_one(&transaction, evidence_kind.label, &evidence)?;
        insert_edge(
            &transaction,
            &scope.user_id,
            evidence_kind.edge,
            id_of(&evidence)?,
        )?;
        write.security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(record)
    }

    fn store_protected_report(
        &self,
        scope: &BookScope,
        read: crate::protected_reporting::ReportRead<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<Vec<(String, Value)>, StoreError> {
        security.require_disclosure(scope, &read.canonical())?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        let rows = read_protected_report(&transaction, scope, read)?;
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(rows)
    }

    fn store_read_protected_ledger(
        &self,
        scope: &BookScope,
        read: crate::protected_ledger_read::LedgerRead<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<Vec<Value>, StoreError> {
        security.require_disclosure(scope, &read.canonical())?;
        let (row_probe, line_probe) = read.limits()?;
        let kind = read.resource.kind().label;
        let journal = read.resource == crate::protected_ledger_read::LedgerResource::Journal;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        let mut entries = {
            let mut query = transaction.prepare(
                "SELECT props FROM records WHERE kind = ?1 AND book_id = ?2
                   AND (?3 IS NULL OR CASE WHEN ?7 THEN id ELSE json_extract(props, '$.account_number') END = ?3)
                   AND (?4 IS NULL OR id > ?4)
                   AND (?5 IS NULL OR json_extract(props, '$.entry_date') >= ?5)
                   AND (?6 IS NULL OR json_extract(props, '$.entry_date') <= ?6)
                   AND (NOT ?7 OR json_extract(props, '$.status') = 'posted')
                 ORDER BY id LIMIT ?8",
            ).map_err(graph)?;
            let rows = query
                .query_map(
                    params![
                        kind,
                        scope.book_id,
                        read.target,
                        read.after,
                        read.start_date,
                        read.end_date,
                        journal,
                        row_probe
                    ],
                    |row| row.get::<_, String>(0),
                )
                .map_err(graph)?;
            rows.map(|row| unquote(&row.map_err(graph)?))
                .collect::<Result<Vec<_>, StoreError>>()?
        };
        if let (Some(limit), [entry]) = (line_probe, entries.as_mut_slice()) {
            let mut query = transaction.prepare(
                "SELECT line.props FROM edges JOIN records line ON line.id = edges.to_id AND line.kind = ?1
                 WHERE edges.from_id = ?2 AND edges.label = ?3 AND line.book_id = ?4
                 ORDER BY json_extract(line.props, '$.line_no'), line.id LIMIT ?5",
            ).map_err(graph)?;
            let rows = query
                .query_map(
                    params![
                        JOURNAL_LINE.label,
                        id_of(entry)?,
                        JOURNAL_LINE.edge,
                        scope.book_id,
                        limit
                    ],
                    |row| row.get::<_, String>(0),
                )
                .map_err(graph)?;
            entry["lines"] = Value::Array(
                rows.map(|row| unquote(&row.map_err(graph)?))
                    .collect::<Result<Vec<_>, StoreError>>()?,
            );
        }
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(entries)
    }

    fn store_next_offline_submission(
        &self,
        scope: &BookScope,
        query: crate::offline_journal::OfflineOutbox<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        security.require_command(scope, &query.command())?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        query.require_device(scope, |kind, book, id| {
            journal_security_row(&transaction, kind, book, id)
        })?;
        let row: Option<String> = transaction.query_row(
            "SELECT props FROM records WHERE kind = 'OfflineJournalPending' AND book_id = ?1 AND user_id = ?2
                AND json_extract(props, '$.status') = 'provisional' AND json_extract(props, '$.device_id') = ?3
                AND (?4 IS NULL OR json_extract(props, '$.lease_digest') = ?4)
             ORDER BY json_extract(props, '$.lease_digest'), length(props -> '$.sequence'), props -> '$.sequence', id LIMIT 1",
            params![scope.book_id, scope.user_id, query.device, query.lease_digest],
            |row| row.get(0),
        ).optional().map_err(graph)?;
        let result = row.map(|row| unquote(&row)).transpose()?;
        if result.is_some() {
            query.require_clock(scope, |kind, book, id| {
                journal_security_row(&transaction, kind, book, id)
            })?;
        }
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(result)
    }

    fn store_apply_offline_receipt(
        &self,
        scope: &BookScope,
        receipt: crate::replica_receipt::ReceiptApplication<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<crate::replica_receipt::AppliedReceipt, StoreError> {
        use crate::{OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_PENDING, OFFLINE_REPLICA_RECEIPT};
        security.require_command(scope, receipt.payload_digest.as_bytes())?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        receipt.require_device(scope, |kind, book, id| {
            journal_security_row(&transaction, kind, book, id)
        })?;
        let pending = owned(
            &transaction,
            OFFLINE_JOURNAL_PENDING.label,
            &scope.book_id,
            receipt.pending_id,
        )?
        .ok_or(StoreError::NotFound)?;
        let prior = owned(
            &transaction,
            OFFLINE_REPLICA_RECEIPT.label,
            &scope.book_id,
            &receipt.receipt_id(),
        )?;
        let clock = owned(
            &transaction,
            OFFLINE_JOURNAL_CLOCK.label,
            &scope.book_id,
            &receipt.clock_id(scope),
        )?
        .ok_or_else(crate::journal_security::evidence_changed)?;
        let clock = receipt.advance_clock(scope, clock)?;
        let write = receipt.plan(scope, pending, prior)?;
        if let Some((pending, proof)) = write.new_records {
            insert_one(&transaction, OFFLINE_REPLICA_RECEIPT.label, &proof)?;
            insert_edge(
                &transaction,
                &scope.user_id,
                OFFLINE_REPLICA_RECEIPT.edge,
                id_of(&proof)?,
            )?;
            insert_replacing(&transaction, OFFLINE_JOURNAL_PENDING.label, &pending)?;
        }
        insert_replacing(&transaction, OFFLINE_JOURNAL_CLOCK.label, &clock)?;
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(write.result)
    }

    fn store_stage_offline_journal(
        &self,
        scope: &BookScope,
        stage: crate::offline_journal::OfflineStage<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<crate::offline_journal::OfflineStageReceipt, StoreError> {
        security.require_command(scope, stage.submission.as_bytes())?;
        use crate::{OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_HEAD, OFFLINE_JOURNAL_PENDING};
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        stage.require_registered_device(scope, |kind, book, id| {
            journal_security_row(&transaction, kind, book, id)
        })?;
        let head = owned(
            &transaction,
            OFFLINE_JOURNAL_HEAD.label,
            &scope.book_id,
            &stage.head_id(scope),
        )?;
        let retained_submission = head
            .as_ref()
            .and_then(|head| head["sequence"].as_u64())
            .map(|sequence| {
                owned(
                    &transaction,
                    OFFLINE_JOURNAL_PENDING.label,
                    &scope.book_id,
                    &stage.pending_id_for(scope, sequence),
                )
            })
            .transpose()?
            .flatten();
        let write = stage.plan(
            scope,
            head,
            owned(
                &transaction,
                OFFLINE_JOURNAL_CLOCK.label,
                &scope.book_id,
                &stage.clock_id(scope),
            )?,
            owned(
                &transaction,
                OFFLINE_JOURNAL_PENDING.label,
                &scope.book_id,
                &stage.pending_id(scope),
            )?,
            retained_submission,
        )?;
        if let Some(pending) = write.pending {
            insert_one(&transaction, OFFLINE_JOURNAL_PENDING.label, &pending)?;
            insert_edge(
                &transaction,
                &scope.user_id,
                OFFLINE_JOURNAL_PENDING.edge,
                id_of(&pending)?,
            )?;
        }
        for (kind, record) in [
            (OFFLINE_JOURNAL_HEAD, write.head),
            (OFFLINE_JOURNAL_CLOCK, write.clock),
        ] {
            insert_replacing(&transaction, kind.label, &record)?;
            insert_edge(&transaction, &scope.user_id, kind.edge, id_of(&record)?)?;
        }
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(write.receipt)
    }

    fn store_invite_protected_member(
        &self,
        scope: &BookScope,
        invitation: crate::protected_book_sharing::Invitation<'_>,
    ) -> Result<Value, StoreError> {
        use crate::protected_book_sharing::{AUDIT, MEMBERSHIP, METADATA};
        invitation.require_command(scope)?;
        let mut connection = self.lock()?;
        let tx = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&tx, scope, Some(invitation.security))?;
        for fence in std::iter::once(invitation.recipient).chain(invitation.organisation_membership)
        {
            fence.require_current(journal_security_row(
                &tx,
                fence.kind().label,
                fence.book_id(),
                fence.id(),
            )?)?;
        }
        if let Some(receipt) = owned(
            &tx,
            AUDIT.label,
            &scope.book_id,
            invitation.security.evidence_id(),
        )? {
            return invitation.replay(scope, &receipt);
        }
        let matching = |kind: &str, path: &str, value: &str| -> Result<Option<Value>, StoreError> {
            let mut query = tx
                .prepare(
                    "SELECT props FROM records WHERE kind = ?1 AND book_id = ?2
                 AND json_extract(props, ?3) = ?4 LIMIT 2",
                )
                .map_err(graph)?;
            let rows = query
                .query_map(params![kind, scope.book_id, path, value], |row| {
                    row.get::<_, String>(0)
                })
                .map_err(graph)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(graph)?;
            if rows.len() > 1 {
                return Err(crate::journal_security::evidence_changed());
            }
            rows.first().map(|props| unquote(props)).transpose()
        };
        let member = matching(MEMBERSHIP.label, "$.member_user_id", invitation.actor())?;
        let key = matching(METADATA.label, "$.key", &invitation.metadata_key())?;
        let effect = invitation.effect(scope, member.as_ref(), key.as_ref())?;
        let save = |kind: RecordKind, row: &Value, replacing: bool| -> Result<(), StoreError> {
            if replacing {
                tx.execute(
                    "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
                    params![row.to_string(), kind.label, scope.book_id, id_of(row)?],
                )
                .map_err(graph)?;
            } else {
                insert_one(&tx, kind.label, row)?;
                insert_edge(&tx, &scope.book_id, kind.edge, id_of(row)?)?;
            }
            Ok(())
        };
        if let Some(row) = effect.member {
            save(MEMBERSHIP, &row, member.is_some())?;
        }
        save(METADATA, &effect.key, key.is_some())?;
        save(AUDIT, &effect.receipt, false)?;
        invitation.security.checked_now()?;
        tx.commit().map_err(graph)?;
        Ok(effect.answer)
    }

    fn store_quarantine_device(
        &self,
        scope: &BookScope,
        command: crate::device_quarantine::DeviceQuarantine<'_>,
    ) -> Result<Value, StoreError> {
        command.require_command(scope)?;
        let mut connection = self.lock()?;
        let tx = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&tx, scope, Some(command.security))?;
        let kind = crate::SYNC_DEVICE;
        let evidence_kind = crate::DEVICE_QUARANTINE_EVIDENCE;
        let current = owned(&tx, kind.label, &scope.book_id, command.device_id)?
            .ok_or(StoreError::NotFound)?;
        if let Some(evidence) = owned(
            &tx,
            evidence_kind.label,
            &scope.book_id,
            command.security.evidence_id(),
        )? {
            return command.replay(scope, &evidence, &current);
        }
        let replacement = command
            .replacement_device_id
            .map(|id| owned(&tx, kind.label, &scope.book_id, id))
            .transpose()?
            .flatten();
        let (updated, evidence, result) = command.write(scope, current, replacement)?;
        tx.execute(
            "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
            params![
                updated.to_string(),
                kind.label,
                scope.book_id,
                command.device_id
            ],
        )
        .map_err(graph)?;
        insert_one(&tx, evidence_kind.label, &evidence)?;
        insert_edge(&tx, &scope.user_id, evidence_kind.edge, id_of(&evidence)?)?;
        command.security.checked_now()?;
        tx.commit().map_err(graph)?;
        Ok(result)
    }

    fn store_change_protected_period(
        &self,
        scope: &BookScope,
        change: crate::protected_period::PeriodChange<'_>,
    ) -> Result<Value, StoreError> {
        change.require_command(scope)?;
        let evidence_kind = crate::PERIOD_SECURITY_EVIDENCE;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(change.security))?;
        if let Some(receipt) = owned(
            &transaction,
            evidence_kind.label,
            &scope.book_id,
            change.security.evidence_id(),
        )? {
            return change.replay(scope, &receipt);
        }
        let active = {
            let mut query = transaction
                .prepare(
                    "SELECT props FROM records
                 WHERE kind = ?1 AND book_id = ?2 AND json_extract(props, '$.period') = ?3
                   AND (COALESCE(json_extract(props, '$.reopened_on'), '') = ''
                        OR json_type(props, '$.reopened_on') <> 'text') LIMIT 2",
                )
                .map_err(graph)?;
            let mut rows = query
                .query(params![CLOSED_PERIOD.label, scope.book_id, change.period()])
                .map_err(graph)?;
            let first = rows
                .next()
                .map_err(graph)?
                .map(|row| row.get::<_, String>(0))
                .transpose()
                .map_err(graph)?;
            if rows.next().map_err(graph)?.is_some() {
                return Err(crate::journal_security::evidence_changed());
            }
            first.map(|text| unquote(&text)).transpose()?
        };
        let write = change.write(scope, active)?;
        let record_id = id_of(&write.record)?;
        if write.create {
            insert_one(&transaction, CLOSED_PERIOD.label, &write.record)?;
            insert_edge(&transaction, &scope.user_id, CLOSED_PERIOD.edge, record_id)?;
        } else {
            transaction
                .execute(
                    "UPDATE records SET props = ?1 WHERE kind = ?2 AND book_id = ?3 AND id = ?4",
                    params![
                        write.record.to_string(),
                        CLOSED_PERIOD.label,
                        scope.book_id,
                        record_id
                    ],
                )
                .map_err(graph)?;
        }
        insert_one(&transaction, evidence_kind.label, &write.evidence)?;
        insert_edge(
            &transaction,
            &scope.user_id,
            evidence_kind.edge,
            id_of(&write.evidence)?,
        )?;
        change.security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(write.record)
    }

    fn store_append_protected_journal(
        &self,
        scope: &BookScope,
        props: Value,
        lines: Vec<Value>,
        unique_reference: bool,
        security: &JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        if journal_predecessor(JOURNAL_ENTRY, &props).is_none() {
            return Err(crate::read::refused(
                "a protected journal requires an integrity stamp",
            ));
        }
        self.create_family(
            JOURNAL_ENTRY,
            scope,
            props,
            JOURNAL_LINE,
            lines,
            FamilyWrite::Journal {
                unique_reference,
                draft: None,
                receipt: None,
                security: Some(security),
            },
        )
    }

    fn store_check_hosted_journal_review(
        &self,
        scope: &BookScope,
        security: &JournalSecurityGuard,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        crate::journal_review::lock_hosted_review(scope, security, |kind, book, id| {
            journal_security_row(&transaction, kind, book, id)
        })?
        .ok_or_else(crate::journal_review::invalid_vote)?;
        transaction.commit().map_err(graph)?;
        Ok(())
    }

    fn store_recover_protected_journal(
        &self,
        scope: &BookScope,
        security: &JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        let Some(evidence) = owned(
            &transaction,
            crate::JOURNAL_SECURITY_EVIDENCE.label,
            &scope.book_id,
            security.evidence_id(),
        )?
        else {
            return Ok(None);
        };
        let entry_id = security.require_replay(scope, &evidence)?;
        security.check_delegation_replay(&evidence, |kind, id| {
            journal_security_row(&transaction, kind.label, Some(&scope.book_id), id)
        })?;
        security.check_offline_replay(scope, &evidence, |kind, book, id| {
            journal_security_row(&transaction, kind, book, id)
        })?;
        if let Some(id) = evidence.get("approval_consumption_id") {
            let id = id
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or_else(evidence_changed)?;
            let consumed = owned(
                &transaction,
                crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                &scope.book_id,
                id,
            )?
            .ok_or_else(evidence_changed)?;
            verify_approval_consumption(&evidence, &consumed)?;
        } else if evidence.get("approval_envelope_sha256").is_some() {
            return Err(evidence_changed());
        }
        let mut journal = owned(&transaction, JOURNAL_ENTRY.label, &scope.book_id, entry_id)?
            .ok_or_else(evidence_changed)?;
        let lines = children_of(&transaction, JOURNAL_LINE, entry_id)?;
        security.verify_replayed_journal(&evidence, &journal, &lines)?;
        journal["lines"] = Value::Array(lines);
        transaction.commit().map_err(graph)?;
        Ok(Some(journal))
    }

    fn store_create_protected_workflow(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        mut record: Value,
        security: &JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        crate::journal_security::require_protected_workflow_kind(kind)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        crate::journal_review::attach_vote_admission(kind, &mut record, security)?;
        let id = id_of(&record)?;
        if owned(&transaction, kind.label, &scope.book_id, id)?.is_some() {
            return Err(StoreError::Conflict(
                "protected workflow record already exists".into(),
            ));
        }
        insert_one(&transaction, kind.label, &record)?;
        insert_edge(&transaction, &scope.user_id, kind.edge, id)?;
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(record)
    }

    fn store_get_protected_workflow(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        security: &JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        crate::journal_security::require_protected_workflow_kind(kind)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        lock_journal_security(&transaction, scope, Some(security))?;
        let record =
            owned(&transaction, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
        security.checked_now()?;
        transaction.commit().map_err(graph)?;
        Ok(record)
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

    fn store_list_by_text(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        query: BookTextQuery<'_>,
    ) -> Result<Vec<Value>, StoreError> {
        let limit = query.validate()?;
        let connection = self.lock()?;
        let direction = query.direction();
        let (property, value) = query.equals.unwrap_or(("id", ""));
        let match_path = format!("$.{property}");
        let order_path = format!("$.{}", query.order_by);
        let missing = query.missing.map(|key| format!("$.{key}"));
        let mut statement = connection
            .prepare(&format!(
                "SELECT props FROM records
             WHERE kind = ?1 AND book_id = ?2
               AND (?3 IS NULL OR (json_type(props, ?4) = 'text' AND json_extract(props, ?4) = ?3))
               AND (?5 IS NULL OR id COLLATE BINARY > ?5)
               AND (?8 IS NULL OR json_extract(props, ?8) IS NULL)
             ORDER BY CASE WHEN json_type(props, ?6) = 'text' THEN json_extract(props, ?6) ELSE '' END COLLATE BINARY {direction},
                      id COLLATE BINARY {direction}
             LIMIT ?7"
            ))
            .map_err(graph)?;
        let value = query.equals.map(|_| value);
        let rows = statement
            .query_map(
                params![
                    kind.label,
                    &scope.book_id,
                    value,
                    match_path,
                    query.after_id,
                    order_path,
                    limit,
                    missing
                ],
                |row| row.get::<_, String>(0),
            )
            .map_err(graph)?;
        rows.map(|row| unquote(&row.map_err(graph)?)).collect()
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
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::sync_device::require_ordinary_patch(kind, &patch)?;
        crate::protected_period::reject_evidence_mutation(kind)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        crate::offline_journal::reject_mutation(kind)?;
        crate::offline_confirmation::reject_mutation(kind)?;
        crate::replica_receipt::reject_mutation(kind)?;
        crate::delegation_usage::reject_mutation(kind)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        if matches!(
            kind,
            CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION
        ) {
            lock_journal_security(&transaction, scope, None)?;
        }
        let mut record =
            owned(&transaction, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
        if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
            for (name, value) in given {
                held.insert(name.clone(), value.clone());
            }
        }
        // an update may not move a record between Books, so the scope columns are written from the stored record
        let (book, user, created) = indexed(&record);
        transaction
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        transaction.commit().map_err(graph)?;
        Ok(record)
    }

    fn store_initialize_security_authority(
        &self,
        scope: &BookScope,
        props: Value,
        deadline: u64,
    ) -> Result<Value, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        check_revision_deadline(Some(deadline))?;
        let id = id_of(&props)?;
        if owned(
            &transaction,
            crate::SECURITY_AUTHORITY.label,
            &scope.book_id,
            id,
        )?
        .is_some()
        {
            return Err(StoreError::Conflict(
                "security authority already exists".into(),
            ));
        }
        insert_one(&transaction, crate::SECURITY_AUTHORITY.label, &props)?;
        insert_edge(
            &transaction,
            &scope.user_id,
            crate::SECURITY_AUTHORITY.edge,
            id,
        )?;
        check_revision_deadline(Some(deadline))?;
        transaction.commit().map_err(graph)?;
        Ok(props)
    }

    fn store_archive_revision(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        change: RevisionWrite<'_>,
    ) -> Result<Value, StoreError> {
        for candidate in [kind, change.archive_kind] {
            crate::access_attempt::reject_mutation(candidate)?;
            crate::protected_period::reject_family_write(candidate)?;
            crate::protected_reconciliation::reject_family_write(candidate)?;
            crate::device_quarantine::reject_mutation(candidate)?;
            crate::offline_journal::reject_mutation(candidate)?;
            crate::offline_confirmation::reject_mutation(candidate)?;
            crate::replica_receipt::reject_mutation(candidate)?;
            crate::delegation_usage::reject_mutation(candidate)?;
        }
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        let mut current = owned(&transaction, kind.label, &scope.book_id, change.id)?
            .ok_or(StoreError::NotFound)?;
        crate::authority_records::require_archive(kind, scope, &change, &current)?;
        change.apply(&mut current)?;
        insert_one(&transaction, change.archive_kind.label, &change.archive)?;
        insert_edge(
            &transaction,
            &scope.user_id,
            change.archive_kind.edge,
            id_of(&change.archive)?,
        )?;
        let (_, _, created_at) = indexed(&current);
        transaction.execute(
            "UPDATE records SET props = ?1, created_at = ?2 WHERE kind = ?3 AND book_id = ?4 AND id = ?5",
            params![current.to_string(), created_at, kind.label, scope.book_id, change.id],
        ).map_err(graph)?;
        check_revision_deadline(change.guard.expires_at_unix_seconds)?;
        transaction.commit().map_err(graph)?;
        Ok(current)
    }

    fn store_delete(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<(), StoreError> {
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::protected_period::reject_evidence_mutation(kind)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        crate::offline_journal::reject_mutation(kind)?;
        crate::offline_confirmation::reject_mutation(kind)?;
        crate::replica_receipt::reject_mutation(kind)?;
        crate::delegation_usage::reject_mutation(kind)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        if matches!(
            kind,
            CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION
        ) {
            lock_journal_security(&transaction, scope, None)?;
        }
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

    fn kinds_held(&self) -> Result<Vec<String>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT DISTINCT kind FROM records ORDER BY kind")
            .map_err(graph)?;
        let rows = statement.query_map([], |row| row.get(0)).map_err(graph)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(graph)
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

    fn store_create_totp_session(
        &self,
        write: crate::totp_session::TotpSessionWrite<'_>,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        let account = journal_security_row(
            &transaction,
            crate::totp_session::ACCOUNT.label,
            None,
            write.account_id,
        )?
        .ok_or(StoreError::NotFound)?;
        let updated = write.update(account)?;
        insert_one(
            &transaction,
            crate::AUTHENTICATED_SESSION.label,
            write.session,
        )?;
        insert_replacing(&transaction, crate::totp_session::ACCOUNT.label, &updated)?;
        transaction.commit().map_err(graph)?;
        Ok(())
    }

    fn store_create_platform(
        &self,
        kind: RecordKind,
        mut props: Value,
    ) -> Result<Value, StoreError> {
        if kind == crate::SYNC_DEVICE {
            crate::sync_device::restored(&mut props)?;
        } else if matches!(
            kind,
            crate::DEVICE_QUARANTINE_EVIDENCE | crate::ACCESS_ATTEMPT
        ) || crate::authority_records::contains(kind)
        {
            if kind == crate::DEVICE_QUARANTINE_EVIDENCE {
                crate::device_quarantine::require_restored(&props)?;
            }
            let require_match = if kind == crate::ACCESS_ATTEMPT {
                crate::access_attempt::require_restore_match
            } else if crate::authority_records::contains(kind) {
                crate::authority_records::require_restore_match
            } else {
                crate::device_quarantine::require_restore_match
            };
            let mut connection = self.lock()?;
            let tx = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(graph)?;
            let existing = tx
                .query_row(
                    "SELECT props FROM records WHERE kind = ?1 AND id = ?2",
                    params![kind.label, id_of(&props)?],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .map_err(graph)?
                .map(|text| unquote(&text))
                .transpose()?;
            if require_match(existing.as_ref(), &props)? {
                insert_one(&tx, kind.label, &props)?;
            }
            tx.commit().map_err(graph)?;
            return Ok(props);
        }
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

    fn store_page_platform(
        &self,
        kind: RecordKind,
        after: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT props FROM records
                 WHERE kind = ?1 AND (?2 IS NULL OR id > ?2)
                 ORDER BY id
                 LIMIT ?3",
            )
            .map_err(graph)?;
        let rows = statement
            .query_map(params![kind.label, after, limit as i64], |row| {
                row.get::<_, String>(0)
            })
            .map_err(graph)?;
        let mut answer = Vec::new();
        for row in rows {
            answer.push(unquote(&row.map_err(graph)?)?);
        }
        Ok(answer)
    }

    fn store_count_platform(&self, kind: RecordKind) -> Result<usize, StoreError> {
        let connection = self.lock()?;
        let counted: i64 = connection
            .query_row(
                "SELECT count(*) FROM records WHERE kind = ?1",
                params![kind.label],
                |row| row.get(0),
            )
            .map_err(graph)?;
        Ok(counted as usize)
    }

    fn store_remove_platform(&self, kind: RecordKind, id: &str) -> Result<bool, StoreError> {
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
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
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::sync_device::require_ordinary_patch(kind, &patch)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        let mut statement = transaction
            .prepare("SELECT props FROM records WHERE kind = ?1 AND id = ?2")
            .map_err(graph)?;
        let text: Option<String> = statement
            .query_row(params![kind.label, id], |row| row.get(0))
            .optional()
            .map_err(graph)?;
        drop(statement);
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
        transaction
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        transaction.commit().map_err(graph)?;
        Ok(Some(record))
    }

    fn store_shared_create(
        &self,
        kind: RecordKind,
        book_id: &str,
        props: Value,
    ) -> Result<Value, StoreError> {
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::protected_reconciliation::reject_family_write(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        let mut props = props;
        props["book_id"] = json!(book_id);
        if kind.label == "SyncEntry" {
            let device = crate::read::field(&props, "device_id");
            let actor = crate::read::field(&props, "author_user_id");
            let mut connection = self.lock()?;
            let tx = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(graph)?;
            let record = owned(&tx, crate::SYNC_DEVICE.label, book_id, device)?
                .ok_or(StoreError::NotFound)?;
            crate::sync_device::require_owner(book_id, actor, device, &record)?;
            insert_one(&tx, kind.label, &props)?;
            tx.commit().map_err(graph)?;
            return Ok(props);
        }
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
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::sync_device::require_ordinary_patch(kind, &patch)?;
        crate::protected_reconciliation::reject_family_write(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        self.shared_update(kind, book_id, id, patch)
    }

    fn store_shared_delete(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<(), StoreError> {
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::protected_reconciliation::reject_family_write(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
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
        let mut connection = self.lock()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(graph)?;
        let mut record =
            owned(&transaction, kind.label, book_id, id)?.ok_or(StoreError::NotFound)?;
        if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
            for (name, value) in given {
                held.insert(name.clone(), value.clone());
            }
        }
        let (book, user, created) = indexed(&record);
        transaction
            .execute(
                "UPDATE records SET props = ?1, book_id = ?2, user_id = ?3, created_at = ?4 WHERE kind = ?5 AND id = ?6",
                params![record.to_string(), book, user, created, kind.label, id],
            )
            .map_err(graph)?;
        transaction.commit().map_err(graph)?;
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
