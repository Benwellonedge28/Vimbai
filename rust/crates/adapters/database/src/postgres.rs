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

use std::sync::{Mutex, MutexGuard};

use postgres::{Client, GenericClient, IsolationLevel, NoTls, Row, Transaction};
use serde_json::{json, Value};

use crate::columns::{checked_property, id_of};
use crate::migrations::{self, Step};
use crate::{
    accrual_changed, apply_prepayment_release, prepayment_release_changed, ACCRUAL, PREPAYMENT,
};
use crate::{
    closes_month, draft_changed, journal_already_reversed, journal_month, journal_period_closed,
    journal_predecessor, journal_predecessor_consumed, journal_reference, journal_reference_taken,
    journal_reversal, journal_reversal_original_missing, journal_tip_from_candidates,
    verify_journal_reversal, BookScope, FamilyWrite, Graph, RecordKind, StoreError, CLOSED_PERIOD,
    JOURNAL_DRAFT, JOURNAL_DRAFT_LINE, JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT,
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

fn period_is_closed(
    client: &mut impl GenericClient,
    scope: &BookScope,
    month: &str,
) -> Result<bool, StoreError> {
    client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM store_records
         WHERE kind = $1 AND book_id = $2 AND props ->> 'period' = $3
           AND (COALESCE(props ->> 'reopened_on', '') = ''
                OR jsonb_typeof(props -> 'reopened_on') <> 'string'))",
            &[&CLOSED_PERIOD.label, &scope.book_id, &month],
        )
        .map_err(fault)?
        .try_get(0)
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

fn check_journal_identity(
    transaction: &mut Transaction<'_>,
    scope: &BookScope,
    props: &Value,
    children: &[Value],
    unique_reference: bool,
) -> Result<(), StoreError> {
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
        if !original.is_some_and(|entry| crate::read::field(&entry, "status") == "posted") {
            return Err(journal_reversal_original_missing());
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
            let mut transaction = book_write(client, predecessor.is_some())?;
            if let Some(predecessor) = predecessor {
                lock_book_journal(&mut transaction, scope)?;
                if let FamilyWrite::Journal {
                    unique_reference, ..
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
                    )?;
                }
                if let Some(month) = journal_month(&props) {
                    if period_is_closed(&mut transaction, scope, &month)? {
                        return Err(journal_period_closed(&month));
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
        self.with(|client| {
            let close = closes_month(kind, &props);
            let mut transaction = book_write(client, close.is_some())?;
            if let Some(month) = close {
                lock_book_journal(&mut transaction, scope)?;
                if period_is_closed(&mut transaction, scope, month)? {
                    return Err(journal_period_closed(month));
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
        self.create_family(kind, scope, props, child, children, FamilyWrite::Record)
    }

    fn store_journal_tip(&self, scope: &BookScope) -> Result<String, StoreError> {
        self.with(|client| journal_tip(client, scope))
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

    fn store_list_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        self.with(|client| {
            let mut records = listed(client, kind.label, Some(&scope.book_id), limit)?;
            for record in &mut records {
                let parent = record
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                record["lines"] = Value::Array(children_of(client, child, &parent)?);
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
        self.with(|client| {
            let mut record =
                owned(client, kind.label, &scope.book_id, id)?.ok_or(StoreError::NotFound)?;
            if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
                for (name, value) in given {
                    held.insert(name.clone(), value.clone());
                }
            }
            // a record may not be moved between Books by an update, so the scope columns come from the stored record
            let book = record.get("book_id").and_then(Value::as_str);
            let user = record.get("user_id").and_then(Value::as_str);
            let created = record.get("created_at").and_then(Value::as_str);
            let updated = client
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            if updated == 0 {
                return Err(StoreError::NotFound);
            }
            Ok(record)
        })
    }

    fn store_delete(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<(), StoreError> {
        self.with(|client| {
            let mut transaction = client.transaction().map_err(fault)?;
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

    fn store_create_platform(&self, kind: RecordKind, props: Value) -> Result<Value, StoreError> {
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

    fn store_remove_platform(&self, kind: RecordKind, id: &str) -> Result<bool, StoreError> {
        self.with(|client| remove(client, kind.label, None, id))
    }

    fn store_update_platform(
        &self,
        kind: RecordKind,
        id: &str,
        patch: Value,
    ) -> Result<Option<Value>, StoreError> {
        self.with(|client| {
            let row = client
                .query_opt(
                    "SELECT props FROM store_records WHERE kind = $1 AND id = $2",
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
            client
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            Ok(Some(record))
        })
    }

    fn store_shared_create(
        &self,
        kind: RecordKind,
        book_id: &str,
        props: Value,
    ) -> Result<Value, StoreError> {
        let mut props = props;
        props["book_id"] = json!(book_id);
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
        self.with(|client| {
            let mut record =
                owned(client, kind.label, book_id, id)?.ok_or(StoreError::NotFound)?;
            if let (Some(held), Some(given)) = (record.as_object_mut(), patch.as_object()) {
                for (name, value) in given {
                    held.insert(name.clone(), value.clone());
                }
            }
            let book = record.get("book_id").and_then(Value::as_str);
            let user = record.get("user_id").and_then(Value::as_str);
            let created = record.get("created_at").and_then(Value::as_str);
            client
                .execute(
                    "UPDATE store_records SET props = $1::jsonb, book_id = $2, user_id = $3, created_at = $4
                     WHERE kind = $5 AND id = $6",
                    &[&record, &book, &user, &created, &kind.label, &id],
                )
                .map_err(fault)?;
            Ok(record)
        })
    }

    fn store_shared_delete(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<(), StoreError> {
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
            "SELECT count(*) > 0 FROM information_schema.tables WHERE table_name = 'schema_version'",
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

/// Bring the schema to the version this build knows, one step per transaction.
///
/// A step that fails half way leaves the previous version recorded, not a half-built schema: the version row is written in
/// the same transaction as the step, so the two cannot disagree.
fn migrate(client: &mut Client) -> Result<(), StoreError> {
    client
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS schema_version (version bigint NOT NULL);
             INSERT INTO schema_version (version)
                 SELECT 0 WHERE NOT EXISTS (SELECT 1 FROM schema_version);",
        )
        .map_err(fault)?;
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
        transaction.batch_execute(step.up).map_err(fault)?;
        transaction
            .execute(
                "UPDATE schema_version SET version = $1",
                &[&((version + 1) as i64)],
            )
            .map_err(fault)?;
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
