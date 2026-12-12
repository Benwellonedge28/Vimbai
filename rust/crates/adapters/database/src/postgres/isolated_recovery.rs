//! Publish an operator-authorised ledger snapshot into a new PostgreSQL schema.

use std::path::Path;

use serde_json::Value;

use crate::{dump::Dump, StoreError};

pub struct RecoveryDestination<'a> {
    pub socket_directory: &'a Path,
    pub database: &'a str,
    pub user: &'a str,
    pub schema: &'a str,
}

fn checked_schema(schema: &str) -> Result<&str, StoreError> {
    let mut bytes = schema.bytes();
    let start = bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_lowercase() || byte == b'_');
    if !start
        || schema.len() > 63
        || schema == "public"
        || schema.starts_with("pg_")
        || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(StoreError::Invalid(
            "invalid isolated PostgreSQL schema name".into(),
        ));
    }
    Ok(schema)
}

#[cfg(unix)]
pub fn publish(
    target: RecoveryDestination<'_>,
    expected: &Dump,
    verify_before_commit: impl FnOnce(&Dump) -> Result<Value, StoreError>,
) -> Result<Value, StoreError> {
    use postgres::{Config, NoTls};

    // This offline command connects only over the configured local Unix socket.
    if !target.socket_directory.is_absolute()
        || target.database.is_empty()
        || target.user.is_empty()
    {
        return Err(StoreError::Invalid(
            "invalid local PostgreSQL recovery destination".into(),
        ));
    }
    let mut client = Config::new()
        .host_path(target.socket_directory)
        .dbname(target.database)
        .user(target.user)
        .connect(NoTls)
        .map_err(|_| internal())?;
    publish_on(&mut client, target.schema, expected, verify_before_commit)
}

#[cfg(unix)]
fn publish_on(
    client: &mut postgres::Client,
    schema: &str,
    expected: &Dump,
    verify_before_commit: impl FnOnce(&Dump) -> Result<Value, StoreError>,
) -> Result<Value, StoreError> {
    use crate::{
        dump::{Edge, Entry},
        JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT,
    };

    let schema = checked_schema(schema)?;
    if expected.records.iter().any(|entry| {
        ![JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT]
            .iter()
            .any(|kind| kind.label == entry.kind)
    }) {
        return Err(StoreError::Invalid(
            "isolated PostgreSQL recovery accepts ledger records only".into(),
        ));
    }
    let fail = |_| internal();
    let mut tx = client.transaction().map_err(fail)?;
    if !tx
        .query_one("SELECT current_setting('fsync') = 'on'", &[])
        .map_err(fail)?
        .try_get::<_, bool>(0)
        .map_err(fail)?
    {
        return Err(StoreError::Conflict(
            "PostgreSQL durability is disabled for recovery publication".into(),
        ));
    }

    // Identifiers passed to these DDL statements were validated above. CREATE
    // SCHEMA has no replacement behavior and all changes stay in one transaction.
    tx.batch_execute(&format!(
        "CREATE SCHEMA \"{schema}\";
         REVOKE ALL ON SCHEMA \"{schema}\" FROM PUBLIC;
         SET LOCAL search_path TO \"{schema}\", pg_temp;
         SET LOCAL synchronous_commit TO on;"
    ))
    .map_err(|error| {
        if error.code() == Some(&postgres::error::SqlState::DUPLICATE_SCHEMA) {
            StoreError::Conflict("isolated PostgreSQL recovery schema already exists".into())
        } else {
            fail(error)
        }
    })?;
    let private: bool = tx
        .query_one(
            "SELECT current_schema()::text = $1 AND NOT EXISTS (
             SELECT 1 FROM pg_catalog.pg_namespace AS namespace
             CROSS JOIN LATERAL pg_catalog.aclexplode(
                 COALESCE(namespace.nspacl, pg_catalog.acldefault('n', namespace.nspowner))
             ) AS grant_entry
             WHERE namespace.nspname = $1 AND grant_entry.grantee <> namespace.nspowner
         )",
            &[&schema],
        )
        .map_err(fail)?
        .try_get(0)
        .map_err(fail)?;
    if !private {
        return Err(StoreError::Conflict(
            "PostgreSQL recovery schema is outside the isolated owner boundary".into(),
        ));
    }

    super::initialize_schema_version(&mut tx).map_err(|_| internal())?;
    for (version, step) in super::SCHEMA.iter().enumerate() {
        super::apply_schema_step(&mut tx, version + 1, step).map_err(|_| internal())?;
    }
    for row in &expected.records {
        super::insert(&mut tx, &row.kind, &row.record, false).map_err(|_| internal())?;
    }
    for edge in &expected.edges {
        super::link(&mut tx, &edge.from, &edge.label, &edge.to).map_err(|_| internal())?;
    }

    let records = tx
        .query("SELECT kind, props FROM store_records", &[])
        .map_err(fail)?
        .into_iter()
        .map(|row| {
            Ok(Entry {
                kind: row.try_get(0).map_err(fail)?,
                record: row.try_get(1).map_err(fail)?,
            })
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    let edges = tx
        .query("SELECT from_id, label, to_id FROM store_edges", &[])
        .map_err(fail)?
        .into_iter()
        .map(|row| {
            Ok(Edge {
                from: row.try_get(0).map_err(fail)?,
                label: row.try_get(1).map_err(fail)?,
                to: row.try_get(2).map_err(fail)?,
            })
        })
        .collect::<Result<Vec<_>, StoreError>>()?;

    tx.batch_execute("CREATE TABLE ledger_recovery_receipt (receipt jsonb NOT NULL);")
        .map_err(fail)?;
    let evidence = verify_before_commit(&Dump { records, edges })?;
    tx.execute(
        "INSERT INTO ledger_recovery_receipt (receipt) VALUES ($1::jsonb)",
        &[&evidence],
    )
    .map_err(fail)?;
    tx.commit().map_err(|_| StoreError::Graph(
        "PostgreSQL recovery commit could not be confirmed. Inspect the isolated schema and its receipt before retrying.".into(),
    ))?;
    Ok(evidence)
}

#[cfg(unix)]
fn internal() -> StoreError {
    StoreError::Graph("isolated PostgreSQL recovery could not stage the ledger".into())
}

#[cfg(not(unix))]
pub fn publish(
    _target: RecoveryDestination<'_>,
    _expected: &Dump,
    _verify_before_commit: impl FnOnce(&Dump) -> Result<Value, StoreError>,
) -> Result<Value, StoreError> {
    Err(StoreError::Graph(
        "isolated PostgreSQL recovery requires the supported Unix socket provider".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn atomic_publication_rolls_back_rejected_readback_and_refuses_replacement() {
        use crate::{dump::Entry, LEDGER_ACCOUNT};
        use postgres::{Client, NoTls};
        use serde_json::json;

        let Some(fixture) = vimbai_test_support::TestSchema::open("vimbai_recovery") else {
            eprintln!("isolated recovery integration skipped without VIMBAI_TEST_POSTGRES");
            return;
        };
        let mut client = Client::connect(fixture.dsn(), NoTls).unwrap();
        let schema = format!(
            "ledger_recovery_{}",
            vimbai_common::ids::service_id().replace('-', "")
        );
        let dump = Dump {
            records: vec![Entry {
                kind: LEDGER_ACCOUNT.label.to_owned(),
                record: json!({"id":"cash", "book_id":"book", "user_id":"actor", "account_number":"1000"}),
            }],
            edges: Vec::new(),
        };
        let rejected = publish_on(&mut client, &schema, &dump, |_| {
            Err(StoreError::Conflict("fixture rejects readback".into()))
        });
        assert!(matches!(rejected, Err(StoreError::Conflict(_))));
        let exists = |client: &mut Client| {
            client
                .query_one(
                    "SELECT EXISTS(SELECT 1 FROM pg_catalog.pg_namespace WHERE nspname = $1)",
                    &[&schema],
                )
                .unwrap()
                .get::<_, bool>(0)
        };
        assert!(!exists(&mut client));

        let outcome = publish_on(&mut client, &schema, &dump, |readback| {
            assert!(dump.differences(readback).is_empty());
            Ok(json!({"stage":"isolated-recovery"}))
        })
        .unwrap();
        assert_eq!(outcome["stage"], "isolated-recovery");
        assert!(exists(&mut client));
        let repeat = publish_on(&mut client, &schema, &dump, |_| {
            panic!("existing schema must never reach the publisher")
        });
        assert!(matches!(repeat, Err(StoreError::Conflict(_))));
        client
            .batch_execute(&format!("DROP SCHEMA \"{schema}\" CASCADE"))
            .unwrap();
    }

    #[test]
    fn accepts_only_new_schema_identifier_syntax() {
        assert!(checked_schema("ledger_recovery_a1").is_ok());
        for name in [
            "",
            "public",
            "pg_catalog",
            "custom.name",
            "invalid-name",
            "0legacy",
            "upperCase",
        ] {
            assert!(checked_schema(name).is_err(), "{name}");
        }
    }
}
