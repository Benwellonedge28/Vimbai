//! The deployment store: Postgres, behind the same semantic doors as the device store.
//!
//! What this backend buys over the JSON file a deployment used to overflow into is not speed:
//!
//! - one transaction for an entry and its lines, and for the edges that say which account each line touched, so a crash
//!   leaves a whole posting or none of it;
//! - a row lock per Book instead of a whole-store lock, so two people in different Books never wait for each other;
//! - `numeric` for an amount if a caller ever wants the database to add two of them, which is why amounts are stored as
//!   their exact text rather than as a float;
//! - an index that answers "this account's postings" by walking back from the account, not by reading the Book.
//!
//! The doors are the only interface. `run` is refused here for the same reason it is refused on the device store: a
//! backend that answered statements would make every future backend a query interpreter, and the whole point of the
//! semantic trait was to stop that.
//!
//! ## Connections
//!
//! A small pool of clients rather than one guarded client: a Book's write and another Book's read are not in each other's
//! way, and a pool that is exhausted blocks rather than failing, because "the database is busy" is not an answer a ledger
//! may give to a person saving an entry.

pub mod isolated_recovery;

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use postgres::{Client, GenericClient, IsolationLevel, NoTls, Row, Transaction};
use serde_json::{json, Value};

use crate::columns::{checked_property, id_of};
use crate::journal_security::{
    approval_already_used, evidence_already_used, evidence_changed, require_protected_path,
    security_authority_head_id, verify_approval_consumption, JournalSecurityGuard,
};
use crate::migrations::{self, Step};
use crate::read;
use crate::{
    accrual_changed, apply_prepayment_release, prepayment_release_changed, BookTextQuery, ACCRUAL,
    PREPAYMENT,
};
use crate::{check_revision_deadline, RevisionWrite};
use crate::{
    close_history_changed, close_history_seen, closes_period, draft_changed,
    journal_already_reversed, journal_day, journal_period_closed, journal_predecessor,
    journal_predecessor_consumed, journal_reference, journal_reference_taken, journal_reversal,
    journal_reversal_original_missing, journal_tip_from_candidates, verify_journal_reversal,
    BookScope, FamilyWrite, Graph, RecordKind, StoreError, CLOSED_PERIOD, JOURNAL_DRAFT,
    JOURNAL_DRAFT_LINE, JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT,
};
use crate::{
    depreciation_changed, duplicate_depreciation, opening_balance_exists, PostingReceipt,
    DEPRECIATION_ENTRY, OPENING_BALANCE,
};
use crate::{
    expense_cash_balance, missing_expense_cash_account, prepayment_cash_amount,
    prepayment_cash_reference_in_use, ExpensePosting, CASH_BANK_ACCOUNT, CASH_ENTRY,
    EXPENSES_JOURNAL,
};
use crate::{prepayment_restore_changed, verify_prepayment_restore, PrepaymentRegisterRestore};

/// One record per row: the kind and id identify it, the columns beside them are the ones a query needs to filter on
/// without opening the JSON, and `props` is the record itself, kept exactly as the caller wrote it.
///
/// The schema is a list of numbered steps rather than one block of `CREATE TABLE`, because a deployment store holds a
/// ledger: the tables already exist on a store that has been running, and what it needs is the steps it has not had, not a
/// re-creation. `migrations::plan` decides which of those to run, so this backend and the device store answer the same
/// question the same way. Append to this list; never edit a step that has shipped.
pub const SCHEMA: &[Step] = &[
    Step {
        name: "0001_records",
        up: "CREATE TABLE IF NOT EXISTS store_records (
                 kind       text   NOT NULL,
                 id         text   NOT NULL,
                 book_id    text,
                 user_id    text,
                 created_at text,
                 seq        bigint NOT NULL,
                 props      jsonb  NOT NULL,
                 PRIMARY KEY (kind, id)
             );
             CREATE INDEX IF NOT EXISTS store_records_by_book ON store_records (kind, book_id, created_at DESC, seq DESC);
             CREATE INDEX IF NOT EXISTS store_records_by_seq  ON store_records (seq);",
        down: "DROP TABLE IF EXISTS store_records;",
    },
    Step {
        name: "0002_edges",
        up: "CREATE TABLE IF NOT EXISTS store_edges (
                 from_id text   NOT NULL,
                 label   text   NOT NULL,
                 to_id   text   NOT NULL,
                 seq     bigint NOT NULL,
                 PRIMARY KEY (from_id, label, to_id)
             );
             CREATE INDEX IF NOT EXISTS store_edges_to ON store_edges (to_id, label);",
        down: "DROP TABLE IF EXISTS store_edges;",
    },
    Step {
        name: "0003_journal_predecessor",
        up: "CREATE INDEX IF NOT EXISTS store_journal_predecessor
             ON store_records (book_id, (props ->> 'prev_hash')) WHERE kind = 'JournalEntry';",
        down: "DROP INDEX IF EXISTS store_journal_predecessor;",
    },
    Step {
        name: "0004_journal_posting_identity",
        up: "CREATE INDEX IF NOT EXISTS store_journal_source_reference
             ON store_records (book_id, (props ->> 'source_module'), (props ->> 'reference_number')) WHERE kind = 'JournalEntry';
             CREATE INDEX IF NOT EXISTS store_journal_reversal_original
             ON store_records (book_id, (props ->> 'reverses_entry_id')) WHERE kind = 'JournalEntry';",
        down: "DROP INDEX IF EXISTS store_journal_reversal_original;
               DROP INDEX IF EXISTS store_journal_source_reference;",
    },
    Step {
        name: "0005_offline_journal_outbox",
        up: "CREATE INDEX IF NOT EXISTS store_offline_outbox_device
            ON store_records (book_id, user_id, (props ->> 'device_id'), (props ->> 'lease_digest'),
                length(props ->> 'sequence'), (props ->> 'sequence'), id)
            WHERE kind = 'OfflineJournalPending' AND props ->> 'status' = 'provisional';",
        down: "DROP INDEX IF EXISTS store_offline_outbox_device;",
    },
    Step {
        name: "0006_protected_ledger_by_book",
        up: "CREATE INDEX IF NOT EXISTS store_protected_ledger_by_book ON store_records (kind, book_id, id COLLATE \"C\");",
        down: "DROP INDEX IF EXISTS store_protected_ledger_by_book;",
    },
    // people were written under `Account`, the label a ledger account has too; a person belongs to no Book
    Step {
        name: "0007_people_apart",
        up: "UPDATE store_records SET kind = 'Person' WHERE kind = 'Account' AND (book_id IS NULL OR book_id = '');",
        down: "UPDATE store_records SET kind = 'Account' WHERE kind = 'Person';",
    },
];

/// A store in a deployment, holding a pool of connections into one database.
pub struct PostgresGraph {
    dsn: String,
    pool: Mutex<Vec<Client>>,
    /// How many connections this store will hold open at once.
    capacity: usize,
}

impl PostgresGraph {
    /// Open a store, creating the tables the first time.
    pub fn connect(dsn: &str, capacity: usize) -> Result<Self, StoreError> {
        let store = Self {
            dsn: dsn.to_owned(),
            pool: Mutex::new(Vec::new()),
            capacity: capacity.max(1),
        };
        store.with(migrate)?;
        Ok(store)
    }

    /// A store pointed at a database, creating the schema, at the address `VIMBAI_POSTGRES_URL` names.
    pub fn from_env() -> Result<Self, StoreError> {
        let dsn = std::env::var("VIMBAI_POSTGRES_URL").map_err(|_| {
            StoreError::Invalid(
                "VIMBAI_POSTGRES_URL is not set, so there is no deployment store to open".into(),
            )
        })?;
        let capacity = std::env::var("VIMBAI_POSTGRES_POOL")
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(8);
        Self::connect(&dsn, capacity)
    }

    /// The schema version this database reports.
    pub fn version(&self) -> Result<i64, StoreError> {
        self.with(version_of)
    }

    /// Undo the last step. Exists so a test can prove a step's `down` is real, and for a release that has to go back.
    pub fn rollback(&self) -> Result<(), StoreError> {
        self.with(rollback)
    }

    fn connection(&self) -> Result<Client, StoreError> {
        {
            let mut pool = self.held()?;
            if let Some(client) = pool.pop() {
                // a connection that died while it sat in the pool (a restart, a killed backend) is replaced rather than
                // handed out: the caller wanted a connection, not an error from somebody else's crash
                if !client.is_closed() {
                    return Ok(client);
                }
            }
        }
        Client::connect(&self.dsn, NoTls).map_err(fault)
    }

    /// Borrow a connection for the length of one operation, and put it back.
    ///
    /// The work runs on a thread of its own, always, and that is not incidental: this client is synchronous and drives its
    /// own runtime internally, so a query issued from inside the engine's async runtime panics with "cannot start a runtime
    /// from within a runtime" - which is exactly what happened the first time the engine was pointed at Postgres. Doing the
    /// blocking work off the async threads is also what keeps a slow query from stalling other requests.
    fn with<T: Send>(
        &self,
        operation: impl FnOnce(&mut Client) -> Result<T, StoreError> + Send,
    ) -> Result<T, StoreError> {
        std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let mut client = self.connection()?;
                let answer = operation(&mut client);
                // only a healthy connection goes back: one that failed mid-statement may be inside a broken transaction
                if answer.is_ok() && !client.is_closed() {
                    if let Ok(mut pool) = self.held() {
                        if pool.len() < self.capacity {
                            pool.push(client);
                        }
                    }
                }
                answer
            });
            worker.join().unwrap_or_else(|_| {
                Err(StoreError::Graph(
                    "the deployment store's worker thread panicked, so the answer is unknown"
                        .into(),
                ))
            })
        })
    }

    fn held(&self) -> Result<MutexGuard<'_, Vec<Client>>, StoreError> {
        self.pool
            .lock()
            .map_err(|_| StoreError::Graph("the connection pool was poisoned".into()))
    }
}

fn fault(error: postgres::Error) -> StoreError {
    let mut detail = format!("{error}");
    let mut source: Option<&(dyn std::error::Error + 'static)> = std::error::Error::source(&error);
    while let Some(cause) = source {
        detail.push_str(&format!(" <- {cause}"));
        source = cause.source();
    }
    StoreError::Graph(format!("the deployment store: {detail}"))
}

fn rows_to_value(rows: &[Row], column: &str) -> Result<Vec<Value>, StoreError> {
    rows.iter()
        .map(|row| row.try_get::<_, Value>(column).map_err(fault))
        .collect()
}

fn insert(
    client: &mut impl GenericClient,
    kind: &str,
    props: &Value,
    replacing: bool,
) -> Result<(), StoreError> {
    let book = props.get("book_id").and_then(Value::as_str);
    let user = props.get("user_id").and_then(Value::as_str);
    let created = props.get("created_at").and_then(Value::as_str);
    let record = props.clone();
    let statement = if replacing {
        // a write through the platform door replaces a record with the same id: a restore and a resumed sync both come
        // through here, and a migration that must be safe to re-run cannot fail on its second attempt
        "INSERT INTO store_records (kind, id, book_id, user_id, created_at, seq, props)
         VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb)
         ON CONFLICT (kind, id) DO UPDATE SET
             book_id = excluded.book_id,
             user_id = excluded.user_id,
             created_at = excluded.created_at,
             props = excluded.props"
    } else {
        "INSERT INTO store_records (kind, id, book_id, user_id, created_at, seq, props)
         VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb)"
    };
    client
        .execute(
            statement,
            &[
                &kind,
                &id_of(props)?,
                &book,
                &user,
                &created,
                &version(),
                &record,
            ],
        )
        .map_err(fault)?;
    Ok(())
}

fn link(
    client: &mut impl GenericClient,
    from: &str,
    label: &str,
    to: &str,
) -> Result<(), StoreError> {
    client
        .execute(
            "INSERT INTO store_edges (from_id, label, to_id, seq) VALUES ($1, $2, $3, $4)
             ON CONFLICT (from_id, label, to_id) DO NOTHING",
            &[&from, &label, &to, &version()],
        )
        .map_err(fault)?;
    Ok(())
}

/// A store-wide increasing number, so "newest first" is stable even inside one microsecond.
fn version() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_micros() as i64)
        .unwrap_or(0)
}

impl Drop for PostgresGraph {
    /// Close the pool on a thread of its own.
    ///
    /// A synchronous client's destructor drives its own runtime, so dropping one inside the engine's runtime panics in a
    /// destructor - which aborts the process rather than unwinding. The engine holds its store for the life of the process
    /// and lets go of it on the way out, so this is the difference between a clean shutdown and a crash at exit.
    fn drop(&mut self) {
        let held = match self.pool.lock() {
            Ok(mut pool) => std::mem::take(&mut *pool),
            Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
        };
        if held.is_empty() {
            return;
        }
        // the thread is detached deliberately: a caller shutting down should not wait on a database's close handshake
        std::thread::spawn(move || drop(held));
    }
}

fn lock_book_journal(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
) -> Result<(), StoreError> {
    let lock_domain = format!("vimbai.journal-append:{}", scope.book_id);
    transaction
        .query_one(
            "SELECT pg_advisory_xact_lock(hashtextextended(current_schema() || ':' || $1, 0))",
            &[&lock_domain],
        )
        .map_err(fault)?;
    Ok(())
}

/// Whether this very period is closed.
fn period_is_closed(
    client: &mut impl GenericClient,
    scope: &BookScope,
    period: &str,
) -> Result<bool, StoreError> {
    client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM store_records
         WHERE kind = $1 AND book_id = $2 AND props ->> 'period' = $3
           AND (COALESCE(props ->> 'reopened_on', '') = ''
                OR jsonb_typeof(props -> 'reopened_on') <> 'string'))",
            &[&CLOSED_PERIOD.label, &scope.book_id, &period],
        )
        .map_err(fault)?
        .try_get(0)
        .map_err(fault)
}

/// How many close records this period has, reopened or not.
fn close_history_of(
    client: &mut impl GenericClient,
    scope: &BookScope,
    period: &str,
) -> Result<i64, StoreError> {
    client
        .query_one(
            "SELECT COUNT(*) FROM store_records
         WHERE kind = $1 AND book_id = $2 AND props ->> 'period' = $3",
            &[&CLOSED_PERIOD.label, &scope.book_id, &period],
        )
        .map_err(fault)?
        .try_get(0)
        .map_err(fault)
}

/// The closed period a day is in: a whole month, or a period from day to day.
fn closed_period_on(
    client: &mut impl GenericClient,
    scope: &BookScope,
    day: &str,
) -> Result<Option<String>, StoreError> {
    client
        .query_opt(
            "SELECT props ->> 'period' FROM store_records
         WHERE kind = $1 AND book_id = $2
           AND (props ->> 'period' = substr($3, 1, 7)
                OR (length(props ->> 'period') = 21
                    AND substr(props ->> 'period', 1, 10) COLLATE \"C\" <= $3
                    AND substr(props ->> 'period', 12, 10) COLLATE \"C\" >= $3))
           AND (COALESCE(props ->> 'reopened_on', '') = ''
                OR jsonb_typeof(props -> 'reopened_on') <> 'string')
         LIMIT 1",
            &[&CLOSED_PERIOD.label, &scope.book_id, &day],
        )
        .map_err(fault)?
        .map(|row| row.try_get(0))
        .transpose()
        .map_err(fault)
}

/// Each check must see the commit of any writer that previously held the Book's lock.
fn book_write(client: &mut Client, guarded: bool) -> Result<Transaction<'_>, StoreError> {
    if guarded {
        client
            .build_transaction()
            .isolation_level(IsolationLevel::ReadCommitted)
            .start()
    } else {
        client.transaction()
    }
    .map_err(fault)
}

fn journal_tip(client: &mut impl GenericClient, scope: &BookScope) -> Result<String, StoreError> {
    let rows = client.query("WITH candidates AS (
                 SELECT (record.props ->> 'entry_hash') AS stamp
                 FROM store_records record
                 WHERE record.kind = 'JournalEntry' AND record.book_id = $1 AND (record.props ->> 'entry_hash') <> ''
                   AND NOT EXISTS (SELECT 1 FROM store_records successor
                       WHERE successor.kind = 'JournalEntry' AND successor.book_id = $1
                         AND (successor.props ->> 'prev_hash') = (record.props ->> 'entry_hash'))
                 LIMIT 2
             )
             SELECT stamp FROM candidates
             UNION ALL
             SELECT NULL WHERE NOT EXISTS (SELECT 1 FROM candidates)
               AND EXISTS (SELECT 1 FROM store_records record
                   WHERE record.kind = 'JournalEntry' AND record.book_id = $1 AND (record.props ->> 'entry_hash') <> '')", &[&scope.book_id]).map_err(fault)?;
    let tips = rows
        .iter()
        .map(|row| row.try_get::<_, Option<String>>(0).map_err(fault))
        .collect::<Result<Vec<_>, StoreError>>()?;
    journal_tip_from_candidates(&tips)
}

fn commit_payment(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    payment: &ExpensePosting,
    kind: RecordKind,
) -> Result<(), StoreError> {
    if kind == PREPAYMENT {
        let reference = crate::read::field(&payment.receipt, "reference_number");
        let rows = transaction
            .query(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2
             AND btrim(props ->> 'voucher_number') = btrim($3)",
                &[&CASH_ENTRY.label, &scope.book_id, &reference],
            )
            .map_err(fault)?;
        for row in rows {
            let cash: Value = row.try_get(0).map_err(fault)?;
            if prepayment_cash_amount(&cash).is_some() {
                return Err(prepayment_cash_reference_in_use());
            }
        }
    }
    if let Some(cash) = &payment.cash {
        let code = crate::read::field(cash, "bank_account");
        let rows = transaction
            .query(
                "SELECT id, props FROM store_records WHERE kind = $1 AND book_id = $2
             AND props ->> 'account_code' = $3 LIMIT 2 FOR UPDATE",
                &[&CASH_BANK_ACCOUNT.label, &scope.book_id, &code],
            )
            .map_err(fault)?;
        let [row] = rows.as_slice() else {
            return Err(missing_expense_cash_account());
        };
        let id: String = row.try_get(0).map_err(fault)?;
        let mut account: Value = row.try_get(1).map_err(fault)?;
        account["current_balance"] = expense_cash_balance(&account, cash, &payment.receipt, kind)?;
        transaction
            .execute(
                "UPDATE store_records SET props = $1 WHERE kind = $2 AND book_id = $3 AND id = $4",
                &[&account, &CASH_BANK_ACCOUNT.label, &scope.book_id, &id],
            )
            .map_err(fault)?;
        insert(transaction, CASH_ENTRY.label, cash, false)?;
        link(transaction, &scope.user_id, CASH_ENTRY.edge, id_of(cash)?)?;
    }
    insert(transaction, kind.label, &payment.receipt, false)?;
    link(
        transaction,
        &scope.user_id,
        kind.edge,
        id_of(&payment.receipt)?,
    )
}

fn commit_opening_balance(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    receipt: &Value,
) -> Result<(), StoreError> {
    let exists: bool = transaction
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM store_records WHERE kind = $1 AND book_id = $2)",
            &[&OPENING_BALANCE.label, &scope.book_id],
        )
        .map_err(fault)?
        .try_get(0)
        .map_err(fault)?;
    if exists {
        return Err(opening_balance_exists());
    }
    insert(transaction, OPENING_BALANCE.label, receipt, false)?;
    link(
        transaction,
        &scope.user_id,
        OPENING_BALANCE.edge,
        id_of(receipt)?,
    )
}

fn commit_accrual_reversal(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    expected: &Value,
    reversal: &Value,
) -> Result<Value, StoreError> {
    let id = id_of(expected)?;
    let row = transaction.query_opt(
        "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
        &[&ACCRUAL.label, &scope.book_id, &id],
    ).map_err(fault)?.ok_or_else(accrual_changed)?;
    let mut record: Value = row.try_get(0).map_err(fault)?;
    if &record != expected {
        return Err(accrual_changed());
    }
    record["reversal_entry_id"] = reversal["id"].clone();
    record["reversed_on"] = reversal["entry_date"].clone();
    let updated = transaction
        .execute(
            "UPDATE store_records SET props = $1 WHERE kind = $2 AND book_id = $3 AND id = $4",
            &[&record, &ACCRUAL.label, &scope.book_id, &id],
        )
        .map_err(fault)?;
    if updated != 1 {
        return Err(accrual_changed());
    }
    Ok(record)
}

fn commit_prepayment_release(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    id: &str,
    period: &str,
    entry: &Value,
    lines: &[Value],
) -> Result<Value, StoreError> {
    let row = transaction.query_opt(
        "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
        &[&PREPAYMENT.label, &scope.book_id, &id],
    ).map_err(fault)?.ok_or_else(prepayment_release_changed)?;
    let updated = apply_prepayment_release(row.try_get(0).map_err(fault)?, period, entry, lines)?;
    let changed = transaction
        .execute(
            "UPDATE store_records SET props = $1 WHERE kind = $2 AND book_id = $3 AND id = $4",
            &[&updated, &PREPAYMENT.label, &scope.book_id, &id],
        )
        .map_err(fault)?;
    if changed != 1 {
        return Err(prepayment_release_changed());
    }
    Ok(updated)
}

fn commit_depreciation(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    expected: &Value,
    journal_id: &str,
) -> Result<Value, StoreError> {
    let id = id_of(expected)?;
    let row = transaction.query_opt(
        "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
        &[&DEPRECIATION_ENTRY.label, &scope.book_id, &id],
    ).map_err(fault)?.ok_or_else(depreciation_changed)?;
    let mut record: Value = row.try_get(0).map_err(fault)?;
    if &record != expected {
        return Err(depreciation_changed());
    }
    let duplicate: bool = transaction.query_one(
        "SELECT EXISTS (SELECT 1 FROM store_records WHERE kind = $1 AND book_id = $2 AND id <> $3
                         AND props ->> 'asset_id' = $4 AND props ->> 'period' = $5)",
        &[&DEPRECIATION_ENTRY.label, &scope.book_id, &id, &crate::read::field(expected, "asset_id"), &crate::read::field(expected, "period")],
    ).map_err(fault)?.try_get(0).map_err(fault)?;
    if duplicate {
        return Err(duplicate_depreciation());
    }
    record["journal_entry_id"] = json!(journal_id);
    let updated = transaction
        .execute(
            "UPDATE store_records SET props = $1 WHERE kind = $2 AND book_id = $3 AND id = $4",
            &[&record, &DEPRECIATION_ENTRY.label, &scope.book_id, &id],
        )
        .map_err(fault)?;
    if updated != 1 {
        return Err(depreciation_changed());
    }
    Ok(record)
}

fn consume_draft(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    id: &str,
    expected: &Value,
) -> Result<(), StoreError> {
    let row = transaction
        .query_opt(
            "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
            &[&JOURNAL_DRAFT.label, &scope.book_id, &id],
        )
        .map_err(fault)?
        .ok_or_else(draft_changed)?;
    let mut draft: Value = row.try_get(0).map_err(fault)?;
    let lines = children_of(transaction, JOURNAL_DRAFT_LINE, id)?;
    draft["lines"] = Value::Array(lines);
    if &draft != expected {
        return Err(draft_changed());
    }
    for line in draft["lines"].as_array().into_iter().flatten() {
        if !delete_record(
            transaction,
            JOURNAL_DRAFT_LINE.label,
            Some(&scope.book_id),
            id_of(line)?,
        )? {
            return Err(draft_changed());
        }
    }
    if !delete_record(transaction, JOURNAL_DRAFT.label, Some(&scope.book_id), id)? {
        return Err(draft_changed());
    }
    Ok(())
}

fn journal_security_row(
    transaction: &mut Transaction<'_>,
    kind: &str,
    book_id: Option<&str>,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    transaction
        .query_opt(
            "SELECT props FROM store_records WHERE kind = $1 AND id = $2
         AND book_id IS NOT DISTINCT FROM $3::text FOR SHARE",
            &[&kind, &id, &book_id],
        )
        .map_err(fault)?
        .map(|row| row.try_get::<_, Value>("props"))
        .transpose()
        .map_err(fault)
}

fn read_protected_report(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    read: crate::protected_reporting::ReportRead<'_>,
) -> Result<Vec<(String, Value)>, StoreError> {
    let (probe, bytes) = read.budget.probes()?;
    let selection = read.selection()?;
    let [first, second, third, fourth] = selection.kinds;
    let limit = if selection.latest { 1 } else { probe };
    let ordering = if selection.latest {
        "ORDER BY props ->> 'statement_date' DESC NULLS LAST, props ->> 'created_at' DESC NULLS LAST, id COLLATE \"C\" DESC"
    } else {
        ""
    };
    let sql = format!(
        "WITH bounded AS (
            SELECT kind, props::text AS props FROM store_records
            WHERE book_id = $1 AND kind IN ($2, $3, $4, $5)
              AND ($6::text IS NULL OR props ->> 'bank_account_number' = $6)
              AND ($7::text IS NULL OR props ->> 'statement_date' >= $7)
              AND ($8::text IS NULL OR props ->> 'statement_date' <= $8)
            {ordering} LIMIT $9
         )
         SELECT kind, CASE WHEN sum(octet_length(props)) OVER () <= $10
            THEN props END FROM bounded"
    );
    let rows = transaction
        .query(
            sql.as_str(),
            &[
                &scope.book_id,
                &first,
                &second,
                &third,
                &fourth,
                &selection.account,
                &selection.from,
                &selection.until,
                &limit,
                &bytes,
            ],
        )
        .map_err(fault)?
        .into_iter()
        .map(|row| {
            Ok((
                row.try_get::<_, String>(0).map_err(fault)?,
                row.try_get::<_, Option<String>>(1).map_err(fault)?,
            ))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    read.budget.require_complete(&rows)?;
    let rows = rows
        .into_iter()
        .map(|(kind, props)| {
            let props = props
                .ok_or_else(|| StoreError::Conflict("report snapshot is incomplete".into()))?;
            let props = serde_json::from_str(&props).map_err(|_| {
                StoreError::Conflict("report snapshot contains an invalid record".into())
            })?;
            Ok((kind, props))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    Ok(rows)
}

fn lock_journal_security(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    guard: Option<&JournalSecurityGuard>,
) -> Result<(), StoreError> {
    let id = security_authority_head_id(&scope.book_id);
    let authority = transaction.query_opt(
        "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR SHARE",
        &[&crate::SECURITY_AUTHORITY.label, &scope.book_id, &id],
    ).map_err(fault)?.map(|row| row.try_get::<_, Value>("props")).transpose().map_err(fault)?;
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
    transaction: &mut Transaction<'_>,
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
        let taken: bool = transaction
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM store_records
                 WHERE kind = 'JournalEntry' AND book_id = $1
                   AND (props ->> 'source_module') = $2 AND (props ->> 'reference_number') = $3)",
                &[&scope.book_id, &source, &reference],
            )
            .map_err(fault)?
            .try_get(0)
            .map_err(fault)?;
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
        let reversed: bool = transaction
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM store_records
             WHERE kind = 'JournalEntry' AND book_id = $1 AND (props ->> 'reverses_entry_id') = $2)",
                &[&scope.book_id, &original_id],
            )
            .map_err(fault)?
            .try_get(0)
            .map_err(fault)?;
        if reversed {
            return Err(journal_already_reversed());
        }
        let original_lines = children_of(transaction, JOURNAL_LINE, original_id)?;
        verify_journal_reversal(&scope.book_id, &original_lines, children)?;
    }
    Ok(())
}

impl PostgresGraph {
    fn create_family(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
        child: RecordKind,
        children: Vec<Value>,
        write: FamilyWrite<'_>,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            // one transaction: an entry without its lines, or lines that are not postings, is a state a ledger may not
            // exist in
            let predecessor = journal_predecessor(kind, &props);
            let mut transaction = book_write(client, kind == JOURNAL_ENTRY)?;
            if kind == JOURNAL_ENTRY {
                lock_book_journal(&mut transaction, scope)?;
                let guard = match write {
                    FamilyWrite::Journal { security, .. } => security,
                    FamilyWrite::Record => None,
                };
                lock_journal_security(&mut transaction, scope, guard)?;
            }
            if let Some(predecessor) = predecessor {
                if let FamilyWrite::Journal {
                    unique_reference,
                    security,
                    ..
                } = write
                {
                    if journal_tip(&mut transaction, scope)? != predecessor {
                        return Err(journal_predecessor_consumed());
                    }
                    check_journal_identity(
                        &mut transaction,
                        scope,
                        &props,
                        &children,
                        unique_reference,
                        security,
                    )?;
                }
                if let Some(day) = journal_day(&props) {
                    if let Some(period) = closed_period_on(&mut transaction, scope, day)? {
                        return Err(journal_period_closed(&period));
                    }
                }
                let consumed: bool = transaction
                    .query_one(
                        "SELECT EXISTS (SELECT 1 FROM store_records
                     WHERE kind = 'JournalEntry' AND book_id = $1 AND props ->> 'prev_hash' = $2)",
                        &[&scope.book_id, &predecessor],
                    )
                    .map_err(fault)?
                    .try_get(0)
                    .map_err(fault)?;
                if consumed {
                    return Err(journal_predecessor_consumed());
                }
            }
            let parent = id_of(&props)?.to_owned();
            if let FamilyWrite::Journal {
                draft: Some(draft), ..
            } = write
            {
                consume_draft(&mut transaction, scope, &parent, draft)?;
            }
            insert(&mut transaction, kind.label, &props, false)?;
            link(&mut transaction, &scope.user_id, kind.edge, &parent)?;
            for line in &children {
                insert(&mut transaction, child.label, line, false)?;
                link(&mut transaction, &parent, child.edge, id_of(line)?)?;
                if let (Some(account), Some(side)) = (
                    line.get("account_number").and_then(Value::as_str),
                    line.get("side").and_then(Value::as_str),
                ) {
                    if let Some(account_id) = account_id(&mut transaction, &scope.book_id, account)?
                    {
                        let label = if side == "debit" {
                            "DEBITED"
                        } else {
                            "CREDITED"
                        };
                        link(&mut transaction, id_of(line)?, label, &account_id)?;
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
                        commit_payment(&mut transaction, scope, expense, EXPENSES_JOURNAL)?;
                        expense.receipt.clone()
                    }
                    PostingReceipt::Prepayment(payment) => {
                        commit_payment(&mut transaction, scope, payment, PREPAYMENT)?;
                        payment.receipt.clone()
                    }
                    PostingReceipt::OpeningBalance(opening) => {
                        commit_opening_balance(&mut transaction, scope, opening)?;
                        opening.clone()
                    }
                    PostingReceipt::Depreciation(register) => {
                        commit_depreciation(&mut transaction, scope, register, &parent)?
                    }
                    PostingReceipt::Accrual(accrual) => {
                        insert(&mut transaction, ACCRUAL.label, accrual, false)?;
                        link(
                            &mut transaction,
                            &scope.user_id,
                            ACCRUAL.edge,
                            id_of(accrual)?,
                        )?;
                        accrual.clone()
                    }
                    PostingReceipt::PrepaymentRelease {
                        prepayment_id,
                        period,
                    } => commit_prepayment_release(
                        &mut transaction,
                        scope,
                        prepayment_id,
                        period,
                        &props,
                        &children,
                    )?,
                    PostingReceipt::AccrualReversal(accrual) => {
                        commit_accrual_reversal(&mut transaction, scope, accrual, &props)?
                    }
                };
                transaction.commit().map_err(fault)?;
                return Ok(saved);
            }
            if let FamilyWrite::Journal {
                security: Some(security),
                ..
            } = write
            {
                let reviewer_deadline = crate::journal_review::lock_hosted_review(
                    scope,
                    security,
                    |kind, book, id| journal_security_row(&mut transaction, kind, book, id),
                )?;
                if let Some(consumed) = security.approval_consumption(&props) {
                    let id = id_of(&consumed)?;
                    if owned(
                        &mut transaction,
                        crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                        &scope.book_id,
                        id,
                    )?
                    .is_some()
                    {
                        return Err(approval_already_used());
                    }
                    insert(
                        &mut transaction,
                        crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                        &consumed,
                        false,
                    )?;
                    link(
                        &mut transaction,
                        &scope.user_id,
                        crate::JOURNAL_APPROVAL_CONSUMPTION.edge,
                        id,
                    )?;
                }
                let evidence = security.evidence(&props)?;
                if let Some(delegation) = security.delegation() {
                    let delegated = delegation.plan(
                        &props,
                        &evidence,
                        security.checked_now()?,
                        |kind, id| {
                            journal_security_row(
                                &mut transaction,
                                kind.label,
                                Some(&scope.book_id),
                                id,
                            )
                        },
                    )?;
                    for counter in delegated.counters {
                        insert(
                            &mut transaction,
                            crate::DELEGATION_QUOTA_COUNTER.label,
                            &counter,
                            true,
                        )?;
                    }
                    insert(
                        &mut transaction,
                        crate::DELEGATION_USE_RECEIPT.label,
                        &delegated.receipt,
                        false,
                    )?;
                    link(
                        &mut transaction,
                        &scope.user_id,
                        crate::DELEGATION_USE_RECEIPT.edge,
                        id_of(&delegated.receipt)?,
                    )?;
                }
                if let Some(confirmation) = security.offline_confirmation() {
                    let (receipt, head) =
                        confirmation.plan(scope, &props, &evidence, |kind, book, id| {
                            journal_security_row(&mut transaction, kind, book, id)
                        })?;
                    insert(
                        &mut transaction,
                        crate::OFFLINE_CONFIRMATION.label,
                        &receipt,
                        false,
                    )?;
                    link(
                        &mut transaction,
                        &scope.user_id,
                        crate::OFFLINE_CONFIRMATION.edge,
                        id_of(&receipt)?,
                    )?;
                    insert(
                        &mut transaction,
                        crate::OFFLINE_CONFIRMATION_HEAD.label,
                        &head,
                        true,
                    )?;
                    link(
                        &mut transaction,
                        &scope.user_id,
                        crate::OFFLINE_CONFIRMATION_HEAD.edge,
                        id_of(&head)?,
                    )?;
                }
                let evidence_id = id_of(&evidence)?;
                let inserted = transaction
                    .execute(
                        "INSERT INTO store_records (kind, id, book_id, user_id, seq, props)
                     VALUES ($1, $2, $3, $4, $5, $6::jsonb)
                     ON CONFLICT (kind, id) DO NOTHING",
                        &[
                            &crate::JOURNAL_SECURITY_EVIDENCE.label,
                            &evidence_id,
                            &scope.book_id,
                            &scope.user_id,
                            &version(),
                            &evidence,
                        ],
                    )
                    .map_err(fault)?;
                if inserted != 1 {
                    return Err(evidence_already_used());
                }
                link(
                    &mut transaction,
                    &scope.user_id,
                    crate::JOURNAL_SECURITY_EVIDENCE.edge,
                    evidence_id,
                )?;
                crate::journal_review::require_current_deadline(security, reviewer_deadline)?;
            }
            transaction.commit().map_err(fault)?;
            let mut answer = props;
            answer["lines"] = Value::Array(children);
            Ok(answer)
        })
    }
}

impl Graph for PostgresGraph {
    fn capabilities(&self) -> crate::Capabilities {
        crate::Capabilities {
            name: "postgres",
            edges: true,
            transactions: true,
        }
    }
    /// Refused on purpose, for the same reason the device store refuses it.
    fn run(&self, _statement: crate::Statement<'_>) -> Result<Vec<Value>, StoreError> {
        Err(StoreError::Graph(
            "the deployment store answers operations, not statements".into(),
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
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            let mut journal = owned(&mut transaction, JOURNAL_ENTRY.label, &scope.book_id, journal_id)?
                .ok_or_else(prepayment_restore_changed)?;
            journal["lines"] = Value::Array(children_of(&mut transaction, JOURNAL_LINE, journal_id)?);
            let cash_row = transaction.query_opt(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
                &[&CASH_ENTRY.label, &scope.book_id, &cash_id],
            ).map_err(fault)?.ok_or_else(prepayment_restore_changed)?;
            let cash: Value = cash_row.try_get(0).map_err(fault)?;
            verify_prepayment_restore(&repair, &journal, &cash)?;
            let blocked: bool = transaction.query_one(
                "SELECT EXISTS (SELECT 1 FROM store_records WHERE book_id = $1 AND (
                    (kind = 'Prepayment' AND (props ->> 'reference_number' = $2
                        OR props ->> 'journal_entry_id' = $3 OR props ->> 'cash_entry_id' = $4))
                    OR (kind = 'JournalEntry' AND (props ->> 'reverses_entry_id' = $3
                        OR (props ->> 'source_module' = 'PrepaymentsJournal'
                            AND starts_with(props ->> 'reference_number', $5))))
                    OR (kind = 'CashEntry' AND id <> $4 AND props ->> 'voucher_number' = $2
                        AND (props ->> 'journal_entry_id' = $3 OR props ->> 'entry_date' = $6))
                ))",
                &[&scope.book_id, &reference, &journal_id, &cash_id, &release_prefix,
                    &crate::read::field(&cash, "entry_date")],
            ).map_err(fault)?.try_get(0).map_err(fault)?;
            if blocked { return Err(prepayment_restore_changed()); }
            insert(&mut transaction, PREPAYMENT.label, &repair.receipt, false)?;
            link(&mut transaction, &scope.user_id, PREPAYMENT.edge, id_of(&repair.receipt)?)?;
            transaction.commit().map_err(fault)
        })?;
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
        self.with(|client| {
            let close = closes_period(kind, &props);
            let guarded = matches!(
                kind,
                JOURNAL_ENTRY | CLOSED_PERIOD | crate::BANK_RECONCILIATION
            );
            let mut transaction = book_write(client, guarded)?;
            if guarded {
                lock_book_journal(&mut transaction, scope)?;
                lock_journal_security(&mut transaction, scope, None)?;
            }
            if let Some(period) = close {
                if period_is_closed(&mut transaction, scope, period)? {
                    return Err(journal_period_closed(period));
                }
                if let Some(seen) = close_history_seen(&props) {
                    if close_history_of(&mut transaction, scope, period)? != seen {
                        return Err(close_history_changed(period));
                    }
                }
            }
            insert(&mut transaction, kind.label, &props, false)?;
            link(&mut transaction, &scope.user_id, kind.edge, id_of(&props)?)?;
            transaction.commit().map_err(fault)?;
            Ok(props)
        })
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
        self.with(|client| journal_tip(client, scope))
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
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(write.security))?;
            let kind = crate::BANK_RECONCILIATION;
            let evidence_kind = crate::RECONCILIATION_SECURITY_EVIDENCE;
            if let Some(evidence) = owned(
                &mut transaction,
                evidence_kind.label,
                &scope.book_id,
                write.security.evidence_id(),
            )? {
                let record = owned(
                    &mut transaction,
                    kind.label,
                    &scope.book_id,
                    crate::read::field(&evidence, "reconciliation_id"),
                )?
                .ok_or_else(crate::journal_security::evidence_changed)?;
                return write.replay(scope, &evidence, record);
            }
            let rows = read_protected_report(&mut transaction, scope, write.snapshot)?;
            let (record, evidence) = write.records(scope, calculate(rows)?)?;
            insert(&mut transaction, kind.label, &record, false)?;
            link(&mut transaction, &scope.user_id, kind.edge, id_of(&record)?)?;
            insert(&mut transaction, evidence_kind.label, &evidence, false)?;
            link(
                &mut transaction,
                &scope.user_id,
                evidence_kind.edge,
                id_of(&evidence)?,
            )?;
            write.security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(record)
        })
    }

    fn store_protected_report(
        &self,
        scope: &BookScope,
        read: crate::protected_reporting::ReportRead<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<Vec<(String, Value)>, StoreError> {
        security.require_disclosure(scope, &read.canonical())?;
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            let rows = read_protected_report(&mut transaction, scope, read)?;
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(rows)
        })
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
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            let mut entries = transaction.query(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2
                   AND ($3::text IS NULL OR CASE WHEN $7::boolean THEN id ELSE props ->> 'account_number' END = $3)
                   AND ($4::text IS NULL OR id COLLATE \"C\" > $4)
                   AND ($5::text IS NULL OR props ->> 'entry_date' >= $5)
                   AND ($6::text IS NULL OR props ->> 'entry_date' <= $6)
                   AND (NOT $7::boolean OR props ->> 'status' = 'posted')
                 ORDER BY id COLLATE \"C\" LIMIT $8",
                &[&kind, &scope.book_id, &read.target, &read.after, &read.start_date, &read.end_date, &journal, &row_probe],
            ).map_err(fault)?.into_iter().map(|row| row.try_get::<_, Value>("props").map_err(fault))
                .collect::<Result<Vec<_>, StoreError>>()?;
            if let (Some(limit), [entry]) = (line_probe, entries.as_mut_slice()) {
                let rows = transaction.query(
                    "SELECT line.props FROM store_edges JOIN store_records line ON line.id = store_edges.to_id AND line.kind = $1
                     WHERE store_edges.from_id = $2 AND store_edges.label = $3 AND line.book_id = $4
                     ORDER BY line.props -> 'line_no', line.id COLLATE \"C\" LIMIT $5",
                    &[&JOURNAL_LINE.label, &id_of(entry)?, &JOURNAL_LINE.edge, &scope.book_id, &limit],
                ).map_err(fault)?;
                entry["lines"] = Value::Array(rows.into_iter().map(|row| row.try_get::<_, Value>("props").map_err(fault))
                    .collect::<Result<Vec<_>, StoreError>>()?);
            }
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(entries)
        })
    }

    fn store_next_offline_submission(
        &self,
        scope: &BookScope,
        query: crate::offline_journal::OfflineOutbox<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        security.require_command(scope, &query.command())?;
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            query.require_device(scope, |kind, book, id| journal_security_row(&mut transaction, kind, book, id))?;
            let result = transaction.query_opt(
                "SELECT props FROM store_records WHERE kind = 'OfflineJournalPending' AND book_id = $1 AND user_id = $2
                    AND props ->> 'status' = 'provisional' AND props ->> 'device_id' = $3
                    AND ($4::text IS NULL OR props ->> 'lease_digest' = $4)
                 ORDER BY props ->> 'lease_digest', length(props ->> 'sequence'), props ->> 'sequence', id LIMIT 1",
                &[&scope.book_id, &scope.user_id, &query.device, &query.lease_digest],
            ).map_err(fault)?.map(|row| row.try_get::<_, Value>("props")).transpose().map_err(fault)?;
            if result.is_some() {
                query.require_clock(scope, |kind, book, id| journal_security_row(&mut transaction, kind, book, id))?;
            }
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(result)
        })
    }

    fn store_apply_offline_receipt(
        &self,
        scope: &BookScope,
        receipt: crate::replica_receipt::ReceiptApplication<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<crate::replica_receipt::AppliedReceipt, StoreError> {
        use crate::{OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_PENDING, OFFLINE_REPLICA_RECEIPT};
        security.require_command(scope, receipt.payload_digest.as_bytes())?;
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            receipt.require_device(scope, |kind, book, id| {
                journal_security_row(&mut transaction, kind, book, id)
            })?;
            let pending = owned(
                &mut transaction,
                OFFLINE_JOURNAL_PENDING.label,
                &scope.book_id,
                receipt.pending_id,
            )?
            .ok_or(StoreError::NotFound)?;
            let prior = owned(
                &mut transaction,
                OFFLINE_REPLICA_RECEIPT.label,
                &scope.book_id,
                &receipt.receipt_id(),
            )?;
            let clock = owned(
                &mut transaction,
                OFFLINE_JOURNAL_CLOCK.label,
                &scope.book_id,
                &receipt.clock_id(scope),
            )?
            .ok_or_else(crate::journal_security::evidence_changed)?;
            let clock = receipt.advance_clock(scope, clock)?;
            let write = receipt.plan(scope, pending, prior)?;
            if let Some((pending, proof)) = write.new_records {
                insert(
                    &mut transaction,
                    OFFLINE_REPLICA_RECEIPT.label,
                    &proof,
                    false,
                )?;
                link(
                    &mut transaction,
                    &scope.user_id,
                    OFFLINE_REPLICA_RECEIPT.edge,
                    id_of(&proof)?,
                )?;
                insert(
                    &mut transaction,
                    OFFLINE_JOURNAL_PENDING.label,
                    &pending,
                    true,
                )?;
            }
            insert(&mut transaction, OFFLINE_JOURNAL_CLOCK.label, &clock, true)?;
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(write.result)
        })
    }

    fn store_stage_offline_journal(
        &self,
        scope: &BookScope,
        stage: crate::offline_journal::OfflineStage<'_>,
        security: &JournalSecurityGuard,
    ) -> Result<crate::offline_journal::OfflineStageReceipt, StoreError> {
        security.require_command(scope, stage.submission.as_bytes())?;
        use crate::{OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_HEAD, OFFLINE_JOURNAL_PENDING};
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            stage.require_registered_device(scope, |kind, book, id| {
                journal_security_row(&mut transaction, kind, book, id)
            })?;
            let head = owned(
                &mut transaction,
                OFFLINE_JOURNAL_HEAD.label,
                &scope.book_id,
                &stage.head_id(scope),
            )?;
            let retained_submission = head
                .as_ref()
                .and_then(|head| head["sequence"].as_u64())
                .map(|sequence| {
                    owned(
                        &mut transaction,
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
                    &mut transaction,
                    OFFLINE_JOURNAL_CLOCK.label,
                    &scope.book_id,
                    &stage.clock_id(scope),
                )?,
                owned(
                    &mut transaction,
                    OFFLINE_JOURNAL_PENDING.label,
                    &scope.book_id,
                    &stage.pending_id(scope),
                )?,
                retained_submission,
            )?;
            if let Some(pending) = write.pending {
                insert(
                    &mut transaction,
                    OFFLINE_JOURNAL_PENDING.label,
                    &pending,
                    false,
                )?;
                link(
                    &mut transaction,
                    &scope.user_id,
                    OFFLINE_JOURNAL_PENDING.edge,
                    id_of(&pending)?,
                )?;
            }
            for (kind, record) in [
                (OFFLINE_JOURNAL_HEAD, write.head),
                (OFFLINE_JOURNAL_CLOCK, write.clock),
            ] {
                insert(&mut transaction, kind.label, &record, true)?;
                link(&mut transaction, &scope.user_id, kind.edge, id_of(&record)?)?;
            }
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(write.receipt)
        })
    }

    fn store_invite_protected_member(
        &self,
        scope: &BookScope,
        invitation: crate::protected_book_sharing::Invitation<'_>,
    ) -> Result<Value, StoreError> {
        use crate::protected_book_sharing::{AUDIT, MEMBERSHIP, METADATA};
        invitation.require_command(scope)?;
        self.with(|client| {
            let mut tx = book_write(client, true)?;
            lock_book_journal(&mut tx, scope)?;
            lock_journal_security(&mut tx, scope, Some(invitation.security))?;
            for fence in std::iter::once(invitation.recipient).chain(invitation.organisation_membership) {
                fence.require_current(journal_security_row(&mut tx, fence.kind().label, fence.book_id(), fence.id())?)?;
            }
            if let Some(receipt) = owned(&mut tx, AUDIT.label, &scope.book_id, invitation.security.evidence_id())? {
                return invitation.replay(scope, &receipt);
            }
            let mut matching = |kind: &str, field: &str, value: &str| -> Result<Option<Value>, StoreError> {
                let rows = tx.query(
                    "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2
                     AND props ->> ($3::text) = $4 LIMIT 2 FOR UPDATE",
                    &[&kind, &scope.book_id, &field, &value],
                ).map_err(fault)?;
                if rows.len() > 1 {
                    return Err(crate::journal_security::evidence_changed());
                }
                rows.first().map(|row| row.try_get("props").map_err(fault)).transpose()
            };
            let member = matching(MEMBERSHIP.label, "member_user_id", invitation.actor())?;
            let key = matching(METADATA.label, "key", &invitation.metadata_key())?;
            let effect = invitation.effect(scope, member.as_ref(), key.as_ref())?;
            let mut save = |kind: RecordKind, row: &Value, replacing: bool| -> Result<(), StoreError> {
                if replacing {
                    tx.execute(
                        "UPDATE store_records SET props = $1::jsonb WHERE kind = $2 AND book_id = $3 AND id = $4",
                        &[&row, &kind.label, &scope.book_id, &id_of(row)?],
                    ).map_err(fault)?;
                } else {
                    insert(&mut tx, kind.label, row, false)?;
                    link(&mut tx, &scope.book_id, kind.edge, id_of(row)?)?;
                }
                Ok(())
            };
            if let Some(row) = effect.member {
                save(MEMBERSHIP, &row, member.is_some())?;
            }
            save(METADATA, &effect.key, key.is_some())?;
            save(AUDIT, &effect.receipt, false)?;
            invitation.security.checked_now()?;
            tx.commit().map_err(fault)?;
            Ok(effect.answer)
        })
    }

    fn store_quarantine_device(
        &self,
        scope: &BookScope,
        command: crate::device_quarantine::DeviceQuarantine<'_>,
    ) -> Result<Value, StoreError> {
        command.require_command(scope)?;
        self.with(|client| {
            let mut tx = book_write(client, true)?;
            lock_book_journal(&mut tx, scope)?;
            lock_journal_security(&mut tx, scope, Some(command.security))?;
            let kind = crate::SYNC_DEVICE;
            let evidence_kind = crate::DEVICE_QUARANTINE_EVIDENCE;
            let current = tx.query_opt(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
                &[&kind.label, &scope.book_id, &command.device_id],
            ).map_err(fault)?.ok_or(StoreError::NotFound)?.try_get("props").map_err(fault)?;
            if let Some(evidence) = owned(&mut tx, evidence_kind.label, &scope.book_id, command.security.evidence_id())? {
                return command.replay(scope, &evidence, &current);
            }
            let replacement = command.replacement_device_id.map(|id| {
                journal_security_row(&mut tx, kind.label, Some(&scope.book_id), id)
            }).transpose()?.flatten();
            let (updated, evidence, result) = command.write(scope, current, replacement)?;
            tx.execute(
                "UPDATE store_records SET props = $1::jsonb WHERE kind = $2 AND book_id = $3 AND id = $4",
                &[&updated, &kind.label, &scope.book_id, &command.device_id],
            ).map_err(fault)?;
            insert(&mut tx, evidence_kind.label, &evidence, false)?;
            link(&mut tx, &scope.user_id, evidence_kind.edge, id_of(&evidence)?)?;
            command.security.checked_now()?;
            tx.commit().map_err(fault)?;
            Ok(result)
        })
    }

    fn store_change_protected_period(
        &self,
        scope: &BookScope,
        change: crate::protected_period::PeriodChange<'_>,
    ) -> Result<Value, StoreError> {
        change.require_command(scope)?;
        let evidence_kind = crate::PERIOD_SECURITY_EVIDENCE;
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(change.security))?;
            if let Some(receipt) = owned(
                &mut transaction, evidence_kind.label, &scope.book_id, change.security.evidence_id(),
            )? {
                return change.replay(scope, &receipt);
            }
            let rows = transaction.query(
                "SELECT props FROM store_records
                 WHERE kind = $1 AND book_id = $2 AND props ->> 'period' = $3
                   AND (COALESCE(props ->> 'reopened_on', '') = ''
                        OR jsonb_typeof(props -> 'reopened_on') <> 'string') LIMIT 2 FOR UPDATE",
                &[&CLOSED_PERIOD.label, &scope.book_id, &change.period()],
            ).map_err(fault)?;
            if rows.len() > 1 {
                return Err(crate::journal_security::evidence_changed());
            }
            let active = rows.first().map(|row| row.try_get::<_, Value>("props")).transpose().map_err(fault)?;
            let write = change.write(scope, active)?;
            let record_id = id_of(&write.record)?;
            if write.create {
                insert(&mut transaction, CLOSED_PERIOD.label, &write.record, false)?;
                link(&mut transaction, &scope.user_id, CLOSED_PERIOD.edge, record_id)?;
            } else {
                transaction.execute(
                    "UPDATE store_records SET props = $1::jsonb WHERE kind = $2 AND book_id = $3 AND id = $4",
                    &[&write.record, &CLOSED_PERIOD.label, &scope.book_id, &record_id],
                ).map_err(fault)?;
            }
            insert(&mut transaction, evidence_kind.label, &write.evidence, false)?;
            link(&mut transaction, &scope.user_id, evidence_kind.edge, id_of(&write.evidence)?)?;
            change.security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(write.record)
        })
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
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            crate::journal_review::lock_hosted_review(scope, security, |kind, book, id| {
                journal_security_row(&mut transaction, kind, book, id)
            })?
            .ok_or_else(crate::journal_review::invalid_vote)?;
            transaction.commit().map_err(fault)?;
            Ok(())
        })
    }

    fn store_recover_protected_journal(
        &self,
        scope: &BookScope,
        security: &JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            let Some(evidence) = owned(
                &mut transaction,
                crate::JOURNAL_SECURITY_EVIDENCE.label,
                &scope.book_id,
                security.evidence_id(),
            )?
            else {
                return Ok(None);
            };
            let entry_id = security.require_replay(scope, &evidence)?;
            security.check_delegation_replay(&evidence, |kind, id| {
                journal_security_row(&mut transaction, kind.label, Some(&scope.book_id), id)
            })?;
            security.check_offline_replay(scope, &evidence, |kind, book, id| {
                journal_security_row(&mut transaction, kind, book, id)
            })?;
            if let Some(id) = evidence.get("approval_consumption_id") {
                let id = id
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .ok_or_else(evidence_changed)?;
                let consumed = owned(
                    &mut transaction,
                    crate::JOURNAL_APPROVAL_CONSUMPTION.label,
                    &scope.book_id,
                    id,
                )?
                .ok_or_else(evidence_changed)?;
                verify_approval_consumption(&evidence, &consumed)?;
            } else if evidence.get("approval_envelope_sha256").is_some() {
                return Err(evidence_changed());
            }
            let mut journal = owned(
                &mut transaction,
                JOURNAL_ENTRY.label,
                &scope.book_id,
                entry_id,
            )?
            .ok_or_else(evidence_changed)?;
            let lines = children_of(&mut transaction, JOURNAL_LINE, entry_id)?;
            security.verify_replayed_journal(&evidence, &journal, &lines)?;
            journal["lines"] = Value::Array(lines);
            transaction.commit().map_err(fault)?;
            Ok(Some(journal))
        })
    }

    fn store_create_protected_workflow(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        mut record: Value,
        security: &JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            crate::journal_security::require_protected_workflow_kind(kind)?;
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            crate::journal_review::attach_vote_admission(kind, &mut record, security)?;
            let id = id_of(&record)?;
            if owned(&mut transaction, kind.label, &scope.book_id, id)?.is_some() {
                return Err(StoreError::Conflict(
                    "protected workflow record already exists".into(),
                ));
            }
            insert(&mut transaction, kind.label, &record, false)?;
            link(&mut transaction, &scope.user_id, kind.edge, id)?;
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(record)
        })
    }

    fn store_get_protected_workflow(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        security: &JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            crate::journal_security::require_protected_workflow_kind(kind)?;
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            lock_journal_security(&mut transaction, scope, Some(security))?;
            let record = owned(&mut transaction, kind.label, &scope.book_id, id)?
                .ok_or(StoreError::NotFound)?;
            security.checked_now()?;
            transaction.commit().map_err(fault)?;
            Ok(record)
        })
    }

    fn store_get(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            owned(client, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)
        })
    }

    fn store_get_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        child: RecordKind,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            let mut record =
                owned(client, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
            record["lines"] = Value::Array(children_of(client, child, id)?);
            Ok(record)
        })
    }

    fn store_list(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| listed(client, kind.label, Some(&scope.book_id), limit))
    }

    fn store_list_after(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        after: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| listed_after(client, kind.label, &scope.book_id, after, limit))
    }

    fn store_list_by_text(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        query: BookTextQuery<'_>,
    ) -> Result<Vec<Value>, StoreError> {
        let limit = query.validate()?;
        let direction = query.direction();
        let (property, value) = query
            .equals
            .map_or(("id", None), |(field, value)| (field, Some(value)));
        self.with(|client| {
            let rows = client
                .query(
                    &format!(
                        "SELECT props FROM store_records
                 WHERE kind = $1 AND book_id = $2
                   AND ($3::text IS NULL OR (jsonb_typeof(props -> $4::text) = 'string' AND props ->> $4::text = $3))
                   AND ($5::text IS NULL OR id COLLATE \"C\" > $5)
                   AND ($8::text IS NULL OR props ->> $8::text IS NULL)
                 ORDER BY CASE WHEN jsonb_typeof(props -> $6::text) = 'string' THEN props ->> $6::text ELSE '' END COLLATE \"C\" {direction},
                          id COLLATE \"C\" {direction}
                 LIMIT $7"
                    ),
                    &[
                        &kind.label,
                        &scope.book_id,
                        &value,
                        &property,
                        &query.after_id,
                        &query.order_by,
                        &limit,
                        &query.missing,
                    ],
                )
                .map_err(fault)?;
            rows_to_value(&rows, "props")
        })
    }

    fn store_list_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| {
            let mut records = listed(client, kind.label, Some(&scope.book_id), limit)?;
            let parents: Vec<&str> = records.iter().map(|row| read::field(row, "id")).collect();
            let mut held = children_of_each(client, child, &parents)?;
            for record in &mut records {
                let children = held.remove(read::field(record, "id")).unwrap_or_default();
                record["lines"] = Value::Array(children);
            }
            Ok(records)
        })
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
        self.with(|client| {
            let mut transaction = book_write(client, matches!(kind, CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION))?;
            if matches!(kind, CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION) {
                lock_book_journal(&mut transaction, scope)?;
                lock_journal_security(&mut transaction, scope, None)?;
            }
            let mut record =
                owned(&mut transaction, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
            if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
                for (name, value) in given {
                    held.insert(name.clone(), value.clone());
                }
            }
            // a record may not be moved between Books by an update, so the scope columns come from the stored record
            let book = record.get("book_id").and_then(Value::as_str);
            let user = record.get("user_id").and_then(Value::as_str);
            let created = record.get("created_at").and_then(Value::as_str);
            let updated = transaction
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            if updated == 0 {
                return Err(StoreError::NotFound);
            }
            transaction.commit().map_err(fault)?;
            Ok(record)
        })
    }

    fn store_initialize_security_authority(
        &self,
        scope: &BookScope,
        props: Value,
        deadline: u64,
    ) -> Result<Value, StoreError> {
        self.with(|client| {
            let mut transaction = book_write(client, true)?;
            lock_book_journal(&mut transaction, scope)?;
            check_revision_deadline(Some(deadline))?;
            let id = id_of(&props)?;
            let created_at = props.get("created_at").and_then(Value::as_str);
            let inserted = transaction
                .execute(
                    "INSERT INTO store_records (kind, id, book_id, user_id, created_at, seq, props)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb)
                 ON CONFLICT (kind, id) DO NOTHING",
                    &[
                        &crate::SECURITY_AUTHORITY.label,
                        &id,
                        &scope.book_id,
                        &scope.user_id,
                        &created_at,
                        &version(),
                        &props,
                    ],
                )
                .map_err(fault)?;
            if inserted != 1 {
                return Err(StoreError::Conflict(
                    "security authority already exists".into(),
                ));
            }
            link(
                &mut transaction,
                &scope.user_id,
                crate::SECURITY_AUTHORITY.edge,
                id,
            )?;
            check_revision_deadline(Some(deadline))?;
            transaction.commit().map_err(fault)?;
            Ok(props)
        })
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
        self.with(|client| {
            let mut transaction = client.transaction().map_err(fault)?;
            let row = transaction.query_opt(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
                &[&kind.label, &scope.book_id, &change.id],
            ).map_err(fault)?.ok_or(StoreError::NotFound)?;
            let mut current: Value = row.try_get("props").map_err(fault)?;
            crate::authority_records::require_archive(kind, scope, &change, &current)?;
            change.apply(&mut current)?;
            insert(&mut transaction, change.archive_kind.label, &change.archive, false)?;
            link(&mut transaction, &scope.user_id, change.archive_kind.edge, id_of(&change.archive)?)?;
            let created_at = current.get("created_at").and_then(Value::as_str);
            transaction.execute(
                "UPDATE store_records SET props = $1::jsonb, created_at = $2 WHERE kind = $3 AND book_id = $4 AND id = $5",
                &[&current, &created_at, &kind.label, &scope.book_id, &change.id],
            ).map_err(fault)?;
            check_revision_deadline(change.guard.expires_at_unix_seconds)?;
            transaction.commit().map_err(fault)?;
            Ok(current)
        })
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
        self.with(|client| {
            let mut transaction = book_write(
                client,
                matches!(
                    kind,
                    CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION
                ),
            )?;
            if matches!(
                kind,
                CLOSED_PERIOD | JOURNAL_ENTRY | JOURNAL_LINE | crate::BANK_RECONCILIATION
            ) {
                lock_book_journal(&mut transaction, scope)?;
                lock_journal_security(&mut transaction, scope, None)?;
            }
            let removed = transaction
                .execute(
                    "DELETE FROM store_records WHERE kind = $1 AND id = $2 AND book_id = $3",
                    &[&kind.label, &id, &scope.book_id],
                )
                .map_err(fault)?;
            if removed == 0 {
                return Err(StoreError::NotFound);
            }
            transaction
                .execute(
                    "DELETE FROM store_edges WHERE from_id = $1 OR to_id = $1",
                    &[&id],
                )
                .map_err(fault)?;
            transaction.commit().map_err(fault)?;
            Ok(())
        })
    }

    fn store_find(
        &self,
        kind: RecordKind,
        property: &str,
        token: &str,
    ) -> Result<Option<Value>, StoreError> {
        let property = checked_property(property)?;
        self.with(|client| {
            let row = client
                .query_opt(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND props ->> $2 = $3
                     ORDER BY created_at DESC, seq DESC LIMIT 1",
                    &[&kind.label, &property, &token],
                )
                .map_err(fault)?;
            row.map(|row| row.try_get::<_, Value>("props").map_err(fault))
                .transpose()
        })
    }

    fn store_lines_for_account(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        child: RecordKind,
        account_number: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| {
            let account =
                account_id(client, &scope.book_id, account_number)?.ok_or(StoreError::NotFound)?;
            // walked from the account inwards, so the answer does not depend on how many entries the Book holds
            let rows = client
                .query(
                    "SELECT l.props AS line, p.props AS entry
                     FROM store_edges e
                     JOIN store_records l ON l.id = e.from_id AND l.kind = $1
                     JOIN store_edges own ON own.to_id = l.id AND own.label = $2
                     JOIN store_records p ON p.id = own.from_id AND p.kind = $3
                     WHERE e.to_id = $4 AND e.label IN ('DEBITED', 'CREDITED') AND l.book_id = $5
                     ORDER BY p.props ->> 'entry_date' DESC, l.seq DESC
                     LIMIT $6",
                    &[
                        &child.label,
                        &child.edge,
                        &kind.label,
                        &account,
                        &scope.book_id,
                        &(limit as i64),
                    ],
                )
                .map_err(fault)?;
            let mut answer = Vec::new();
            for row in rows {
                let line: Value = row.try_get("line").map_err(fault)?;
                let entry: Value = row.try_get("entry").map_err(fault)?;
                answer.push(json!({
                    "l": line,
                    "entry_id": entry.get("id").cloned().unwrap_or(Value::Null),
                    "entry_date": entry.get("entry_date").cloned().unwrap_or(Value::Null),
                    "entry_description": entry.get("description").cloned().unwrap_or(Value::Null),
                }));
            }
            Ok(answer)
        })
    }

    fn kinds_held(&self) -> Result<Vec<String>, StoreError> {
        self.with(|client| {
            client
                .query("SELECT DISTINCT kind FROM store_records ORDER BY kind", &[])
                .map_err(fault)?
                .iter()
                .map(|row| row.try_get(0).map_err(fault))
                .collect()
        })
    }

    fn all_edges(&self) -> Result<Vec<(String, String, String)>, StoreError> {
        self.with(|client| {
            let rows = client
                .query(
                    "SELECT from_id, label, to_id FROM store_edges ORDER BY seq, from_id, label, to_id",
                    &[],
                )
                .map_err(fault)?;
            rows.iter()
                .map(|row| {
                    Ok((
                        row.try_get::<_, String>(0).map_err(fault)?,
                        row.try_get::<_, String>(1).map_err(fault)?,
                        row.try_get::<_, String>(2).map_err(fault)?,
                    ))
                })
                .collect()
        })
    }

    fn create_edge(&self, from: &str, label: &str, to: &str) -> Result<(), StoreError> {
        self.with(|client| link(client, from, label, to))
    }

    fn store_create_totp_session(
        &self,
        write: crate::totp_session::TotpSessionWrite<'_>,
    ) -> Result<(), StoreError> {
        self.with(|client| {
            let mut transaction = client.transaction().map_err(fault)?;
            let kind = crate::totp_session::ACCOUNT.label;
            let row = transaction.query_opt(
                "SELECT props FROM store_records WHERE kind = $1 AND id = $2 AND book_id IS NULL FOR UPDATE",
                &[&kind, &write.account_id],
            ).map_err(fault)?.ok_or(StoreError::NotFound)?;
            let updated = write.update(row.try_get("props").map_err(fault)?)?;
            insert(&mut transaction, crate::AUTHENTICATED_SESSION.label, write.session, false)?;
            insert(&mut transaction, kind, &updated, true)?;
            transaction.commit().map_err(fault)?;
            Ok(())
        })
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
            return self.with(|client| {
                let mut tx = client.transaction().map_err(fault)?;
                let existing = tx
                    .query_opt(
                        "SELECT props FROM store_records WHERE kind = $1 AND id = $2 FOR UPDATE",
                        &[&kind.label, &id_of(&props)?],
                    )
                    .map_err(fault)?
                    .map(|row| row.try_get::<_, Value>("props"))
                    .transpose()
                    .map_err(fault)?;
                if require_match(existing.as_ref(), &props)? {
                    insert(&mut tx, kind.label, &props, false)?;
                }
                tx.commit().map_err(fault)?;
                Ok(props)
            });
        }
        self.with(|client| {
            insert(client, kind.label, &props, true)?;
            Ok(props)
        })
    }

    fn store_get_platform(&self, kind: RecordKind, id: &str) -> Result<Option<Value>, StoreError> {
        self.with(|client| {
            let row = client
                .query_opt(
                    "SELECT props FROM store_records WHERE kind = $1 AND id = $2",
                    &[&kind.label, &id],
                )
                .map_err(fault)?;
            row.map(|row| row.try_get::<_, Value>("props").map_err(fault))
                .transpose()
        })
    }

    fn store_find_platform(
        &self,
        kind: RecordKind,
        property: &str,
        token: &str,
    ) -> Result<Option<Value>, StoreError> {
        let property = checked_property(property)?;
        self.with(|client| {
            let row = client
                .query_opt(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND props ->> $2 = $3
                     ORDER BY created_at DESC, seq DESC LIMIT 1",
                    &[&kind.label, &property, &token],
                )
                .map_err(fault)?;
            row.map(|row| row.try_get::<_, Value>("props").map_err(fault))
                .transpose()
        })
    }

    fn store_matching_platform(
        &self,
        kind: RecordKind,
        property: &str,
        value: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let property = checked_property(property)?;
        self.with(|client| {
            let rows = client
                .query(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND props ->> $2 = $3
                     ORDER BY created_at DESC, seq DESC LIMIT $4",
                    &[&kind.label, &property, &value, &(limit as i64)],
                )
                .map_err(fault)?;
            rows_to_value(&rows, "props")
        })
    }

    fn store_list_platform(
        &self,
        kind: RecordKind,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| listed(client, kind.label, None, limit))
    }

    fn store_page_platform(
        &self,
        kind: RecordKind,
        after: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| {
            let rows = client
                .query(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND ($2::text IS NULL OR id COLLATE \"C\" > $2)
                     ORDER BY id COLLATE \"C\" LIMIT $3",
                    &[&kind.label, &after, &(limit as i64)],
                )
                .map_err(fault)?;
            rows_to_value(&rows, "props")
        })
    }

    fn store_count_platform(&self, kind: RecordKind) -> Result<usize, StoreError> {
        self.with(|client| {
            let row = client
                .query_one(
                    "SELECT count(*) FROM store_records WHERE kind = $1",
                    &[&kind.label],
                )
                .map_err(fault)?;
            let counted: i64 = row.get(0);
            Ok(counted as usize)
        })
    }

    fn store_remove_platform(&self, kind: RecordKind, id: &str) -> Result<bool, StoreError> {
        crate::authority_records::reject_mutation(kind)?;
        crate::access_attempt::reject_mutation(kind)?;
        crate::protected_reconciliation::reject_evidence_mutation(kind)?;
        crate::device_quarantine::reject_mutation(kind)?;
        self.with(|client| remove(client, kind.label, None, id))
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
        self.with(|client| {
            let mut transaction = client.transaction().map_err(fault)?;
            let row = transaction
                .query_opt(
                    "SELECT props FROM store_records WHERE kind = $1 AND id = $2 FOR UPDATE",
                    &[&kind.label, &id],
                )
                .map_err(fault)?;
            let Some(row) = row else { return Ok(None) };
            let mut record: Value = row.try_get("props").map_err(fault)?;
            if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
                for (name, value) in given {
                    held.insert(name.clone(), value.clone());
                }
            }
            let book = record.get("book_id").and_then(Value::as_str);
            let user = record.get("user_id").and_then(Value::as_str);
            let created = record.get("created_at").and_then(Value::as_str);
            transaction
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            transaction.commit().map_err(fault)?;
            Ok(Some(record))
        })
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
            return self.with(|client| {
                let mut tx = client.transaction().map_err(fault)?;
                let device = crate::read::field(&props, "device_id");
                let actor = crate::read::field(&props, "author_user_id");
                let record =
                    journal_security_row(&mut tx, crate::SYNC_DEVICE.label, Some(book_id), device)?
                        .ok_or(StoreError::NotFound)?;
                crate::sync_device::require_owner(book_id, actor, device, &record)?;
                insert(&mut tx, kind.label, &props, false)?;
                tx.commit().map_err(fault)?;
                Ok(props)
            });
        }
        self.with(|client| {
            insert(client, kind.label, &props, false)?;
            Ok(props)
        })
    }

    fn store_shared_get(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<Value, StoreError> {
        self.with(|client| owned(client, kind.label, book_id, id)?.ok_or(StoreError::NotFound))
    }

    fn store_shared_list(
        &self,
        kind: RecordKind,
        book_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| listed(client, kind.label, Some(book_id), limit))
    }

    fn store_shared_where(
        &self,
        kind: RecordKind,
        book_id: &str,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        let property = checked_property(property)?;
        let token = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        self.with(|client| {
            let rows = client
                .query(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND book_id = $2 AND props ->> $3 = $4
                     ORDER BY created_at DESC, seq DESC",
                    &[&kind.label, &book_id, &property, &token],
                )
                .map_err(fault)?;
            rows_to_value(&rows, "props")
        })
    }

    fn store_shared_everywhere(
        &self,
        kind: RecordKind,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        let property = checked_property(property)?;
        let token = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        self.with(|client| {
            let rows = client
                .query(
                    "SELECT props FROM store_records
                     WHERE kind = $1 AND props ->> $2 = $3
                     ORDER BY created_at DESC, seq DESC",
                    &[&kind.label, &property, &token],
                )
                .map_err(fault)?;
            rows_to_value(&rows, "props")
        })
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
        self.with(|client| {
            let mut transaction = client.transaction().map_err(fault)?;
            let row = transaction.query_opt(
                "SELECT props FROM store_records WHERE kind = $1 AND book_id = $2 AND id = $3 FOR UPDATE",
                &[&kind.label, &book_id, &id],
            ).map_err(fault)?.ok_or(StoreError::NotFound)?;
            let mut record: Value = row.try_get("props").map_err(fault)?;
            if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
                for (name, value) in given {
                    held.insert(name.clone(), value.clone());
                }
            }
            let book = record.get("book_id").and_then(Value::as_str);
            let user = record.get("user_id").and_then(Value::as_str);
            let created = record.get("created_at").and_then(Value::as_str);
            transaction
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            transaction.commit().map_err(fault)?;
            Ok(record)
        })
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
        self.with(|client| {
            if remove(client, kind.label, Some(book_id), id)? {
                Ok(())
            } else {
                Err(StoreError::NotFound)
            }
        })
    }
}

fn owned(
    client: &mut impl GenericClient,
    kind: &str,
    book_id: &str,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    let row = client
        .query_opt(
            "SELECT props FROM store_records WHERE kind = $1 AND id = $2 AND book_id = $3",
            &[&kind, &id, &book_id],
        )
        .map_err(fault)?;
    row.map(|row| row.try_get::<_, Value>("props").map_err(fault))
        .transpose()
}

/// A Book's records after a place, in id order, seeked by the database rather than by the caller.
fn listed_after(
    client: &mut impl GenericClient,
    kind: &str,
    book_id: &str,
    after: &str,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    let rows = client
        .query(
            "SELECT props FROM store_records
             WHERE kind = $1 AND book_id = $2 AND props ->> 'id' > $3
             ORDER BY props ->> 'id' LIMIT $4",
            &[&kind, &book_id, &after, &(limit as i64)],
        )
        .map_err(fault)?;
    rows_to_value(&rows, "props")
}

fn listed(
    client: &mut impl GenericClient,
    kind: &str,
    book_id: Option<&str>,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    let rows = client
        .query(
            "SELECT props FROM store_records
             WHERE kind = $1 AND ($2::text IS NULL OR book_id = $2)
             ORDER BY created_at DESC, seq DESC LIMIT $3",
            &[&kind, &book_id, &(limit as i64)],
        )
        .map_err(fault)?;
    rows_to_value(&rows, "props")
}

fn children_of(
    client: &mut impl GenericClient,
    child: RecordKind,
    parent: &str,
) -> Result<Vec<Value>, StoreError> {
    let rows = client
        .query(
            "SELECT c.props FROM store_edges e
             JOIN store_records c ON c.id = e.to_id AND c.kind = $1
             WHERE e.from_id = $2 AND e.label = $3
             ORDER BY c.seq ASC",
            &[&child.label, &parent, &child.edge],
        )
        .map_err(fault)?;
    rows_to_value(&rows, "props")
}

/// The children of many records in one read, so that a long journal is not one question to the server for every entry.
fn children_of_each(
    client: &mut impl GenericClient,
    child: RecordKind,
    parents: &[&str],
) -> Result<HashMap<String, Vec<Value>>, StoreError> {
    let rows = client
        .query(
            "SELECT e.from_id, c.props FROM store_edges e
             JOIN store_records c ON c.id = e.to_id AND c.kind = $1
             WHERE e.from_id = ANY($2) AND e.label = $3
             ORDER BY c.seq ASC",
            &[&child.label, &parents, &child.edge],
        )
        .map_err(fault)?;
    let mut held: HashMap<String, Vec<Value>> = HashMap::new();
    for (row, props) in rows.iter().zip(rows_to_value(&rows, "props")?) {
        let parent: String = row.try_get("from_id").map_err(fault)?;
        held.entry(parent).or_default().push(props);
    }
    Ok(held)
}

fn account_id(
    client: &mut impl GenericClient,
    book_id: &str,
    account_number: &str,
) -> Result<Option<String>, StoreError> {
    let row = client
        .query_opt(
            "SELECT id FROM store_records
             WHERE kind = $1 AND book_id = $2 AND props ->> 'account_number' = $3
             ORDER BY created_at DESC, seq DESC LIMIT 1",
            &[&LEDGER_ACCOUNT.label, &book_id, &account_number],
        )
        .map_err(fault)?;
    row.map(|row| row.try_get::<_, String>("id").map_err(fault))
        .transpose()
}

fn remove(
    client: &mut impl GenericClient,
    kind: &str,
    book_id: Option<&str>,
    id: &str,
) -> Result<bool, StoreError> {
    let mut transaction = client.transaction().map_err(fault)?;
    let removed = delete_record(&mut transaction, kind, book_id, id)?;
    transaction.commit().map_err(fault)?;
    Ok(removed)
}

fn delete_record(
    transaction: &mut Transaction<'_>,
    kind: &str,
    book_id: Option<&str>,
    id: &str,
) -> Result<bool, StoreError> {
    let removed = transaction
        .execute(
            "DELETE FROM store_records WHERE kind = $1 AND id = $2 AND ($3::text IS NULL OR book_id = $3)",
            &[&kind, &id, &book_id],
        )
        .map_err(fault)?;
    if removed == 0 {
        return Ok(false);
    }
    transaction
        .execute(
            "DELETE FROM store_edges WHERE from_id = $1 OR to_id = $1",
            &[&id],
        )
        .map_err(fault)?;
    Ok(true)
}

/// The kinds this module names in its queries, checked at compile time by being used: a rename in the ledger's own
/// vocabulary would otherwise break a query that nothing reads until a posting is walked.
const _: [RecordKind; 2] = [JOURNAL_ENTRY, JOURNAL_LINE];

/// The version the database reports, or -1 when it has no version row to report.
fn version_of(client: &mut Client) -> Result<i64, StoreError> {
    let present: bool = client
        .query_one(
            "SELECT count(*) > 0 FROM information_schema.tables WHERE table_name = 'schema_version' AND table_schema = current_schema()",
            &[],
        )
        .map(|row| row.get(0))
        .map_err(fault)?;
    if !present {
        return Ok(-1);
    }
    let row = client
        .query_opt("SELECT version FROM schema_version", &[])
        .map_err(fault)?;
    Ok(row.map(|row| row.get::<_, i64>(0)).unwrap_or(0))
}

fn initialize_schema_version(client: &mut impl GenericClient) -> Result<(), StoreError> {
    client
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS schema_version (version bigint NOT NULL);
         INSERT INTO schema_version (version)
             SELECT 0 WHERE NOT EXISTS (SELECT 1 FROM schema_version);",
        )
        .map_err(fault)
}

fn apply_schema_step(
    client: &mut impl GenericClient,
    version: usize,
    step: &Step,
) -> Result<(), StoreError> {
    let version = i64::try_from(version)
        .map_err(|_| StoreError::Graph("schema version exceeds provider capacity".into()))?;
    client.batch_execute(step.up).map_err(fault)?;
    client
        .execute("UPDATE schema_version SET version = $1", &[&version])
        .map_err(fault)?;
    Ok(())
}

/// Bring the schema to the version this build knows, one step per transaction.
///
/// A step that fails half way leaves the previous version recorded, not a half-built schema: the version row is written in
/// the same transaction as the step, so the two cannot disagree.
fn migrate(client: &mut Client) -> Result<(), StoreError> {
    initialize_schema_version(client)?;
    let Some((from, to)) = migrations::decide(
        version_of(client)?,
        SCHEMA,
        migrations::mode_from_env(),
        "deployment",
    )?
    else {
        return Ok(());
    };
    for (version, step) in SCHEMA.iter().enumerate().take(to).skip(from) {
        let mut transaction = client.transaction().map_err(fault)?;
        apply_schema_step(&mut transaction, version + 1, step)?;
        transaction.commit().map_err(fault)?;
    }
    Ok(())
}

/// Undo the last applied step, and record the version below it.
fn rollback(client: &mut Client) -> Result<(), StoreError> {
    let found = version_of(client)?;
    if found <= 0 {
        return Ok(());
    }
    let step = &SCHEMA[(found - 1) as usize];
    let mut transaction = client.transaction().map_err(fault)?;
    transaction.batch_execute(step.down).map_err(fault)?;
    transaction
        .execute("UPDATE schema_version SET version = $1", &[&(found - 1)])
        .map_err(fault)?;
    transaction.commit().map_err(fault)?;
    Ok(())
}
