# SQLITE-ROLLBACK-COMPAT: Persistent local SQLite

**Status:** Proposed / NotRun. Use the persistent local profile; memory-mode results are not durable local evidence.

## Comparison

Test reverse selection only when newly admitted writes and current retention/access fences remain representable.

## Required independent evidence

Verify current on-disk revision and retained effects are readable and safely writable by prior version.

Use only isolated synthetic fixtures. Compare control and contrast under the same pinned candidate, backend revision, driver/config identity, policy revision and admitted source cut. Retain original operation identity for uncertain effects. Mark unavailable mandatory evidence Blocked or NotRun; an unsupported optional capability is permitted only when the release does not advertise it.

## Pinned source context

[sqlite_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/sqlite_store.rs) (blob `ec3bdcf275ebd9fa140974131ac8c7d2a1260ffe`). These references do not certify the provider or this case. See [the source observations](../BATCH-028-SOURCE-EVIDENCE.md) for proven scope.
