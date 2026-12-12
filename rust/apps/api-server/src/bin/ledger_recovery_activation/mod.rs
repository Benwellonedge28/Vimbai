//! Publish a verified ledger recovery into an exact, isolated database destination.

use std::path::Path;

use security_services::recovery::{
    activation::VerifiedActivation, evidence::RecoveryEvidence, recovery_policy::PublicationTarget,
};
use store::StoreError;

#[cfg(unix)]
pub fn publish_isolated_sqlite(
    recovery: VerifiedActivation,
    directory: &Path,
) -> Result<RecoveryEvidence, StoreError> {
    use std::{
        fs::{self, DirBuilder, File, OpenOptions},
        os::unix::fs::{DirBuilderExt, OpenOptionsExt},
        path::PathBuf,
    };
    use store::{dump::Dump, sqlite::SqliteGraph};

    struct Unpublished(Option<PathBuf>);
    impl Drop for Unpublished {
        fn drop(&mut self) {
            if let Some(path) = &self.0 {
                let _ = fs::remove_dir_all(path);
            }
        }
    }

    let io = |error: std::io::Error| {
        StoreError::Graph(format!(
            "ledger recovery file operation failed: {}",
            error.kind()
        ))
    };
    recovery.require_destination(&PublicationTarget::sqlite(directory)?)?;
    let parent = directory
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent_file = File::open(parent).map_err(io)?;
    DirBuilder::new()
        .mode(0o700)
        .create(directory)
        .map_err(io)?;
    let mut unpublished = Unpublished(Some(directory.to_path_buf()));
    let staged = directory.join("staged-ledger.sqlite");
    let published = directory.join("ledger.sqlite");
    let receipt_path = directory.join("recovery-receipt.json");
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&staged)
        .map_err(io)?;

    let graph = SqliteGraph::open(&staged)?;
    recovery.dump().restore(&graph)?;
    let limit = recovery
        .dump()
        .records
        .len()
        .checked_add(1)
        .ok_or_else(|| StoreError::Conflict("recovery readback budget overflow".into()))?;
    let actual = Dump::take(&graph, limit)?;
    recovery.require_readback(&actual)?;
    graph.finish_isolated_recovery()?;
    drop(graph);
    File::open(&staged)
        .and_then(|file| file.sync_all())
        .map_err(io)?;

    let evidence = recovery.publication_evidence()?;
    let mut receipt = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&receipt_path)
        .map_err(io)?;
    serde_json::to_writer(&mut receipt, &evidence)
        .map_err(|_| StoreError::Graph("could not write isolated recovery evidence".into()))?;
    receipt.sync_all().map_err(io)?;
    let directory_handle = File::open(directory).map_err(io)?;
    directory_handle.sync_all().map_err(io)?;
    parent_file.sync_all().map_err(io)?;
    recovery.require_current()?;
    fs::hard_link(&staged, &published).map_err(io)?;
    unpublished.0 = None;
    directory_handle.sync_all().map_err(io)?;
    fs::remove_file(&staged).map_err(io)?;
    directory_handle.sync_all().map_err(io)?;
    Ok(evidence)
}

#[cfg(not(unix))]
pub fn publish_isolated_sqlite(
    _recovery: VerifiedActivation,
    _directory: &Path,
) -> Result<RecoveryEvidence, StoreError> {
    Err(StoreError::Graph(
        "isolated ledger publication requires the supported Unix filesystem provider".into(),
    ))
}

pub fn publish_isolated_postgres(
    recovery: VerifiedActivation,
    target: store::postgres::isolated_recovery::RecoveryDestination<'_>,
) -> Result<serde_json::Value, StoreError> {
    recovery.require_destination(&PublicationTarget::postgres(
        target.socket_directory,
        target.database,
        target.user,
        target.schema,
    )?)?;
    store::postgres::isolated_recovery::publish(target, recovery.dump(), |actual| {
        recovery.require_readback(actual)?;
        let evidence = recovery.publication_evidence()?;
        serde_json::to_value(evidence).map_err(|_| {
            StoreError::Graph("could not encode isolated PostgreSQL recovery evidence".into())
        })
    })
}
