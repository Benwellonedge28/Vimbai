# delete_backup: API preservation contract

**Domain:** data. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 146–150](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs#L146-L150) at Git blob `6881bcf863681d3e32d998e9c5644c944bbe2523`. [Existing file companion](../../../rust/crates/domains/data/src/backup.rs.md).

```rust
pub fn delete_backup(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    backup_id: &str,
) -> Result<Value, StoreError>
```

The pinned module describes metadata registration, not archiving; its checksum covers backup identity rather than archived bytes. Independently verified archive bytes and isolated restore evidence are required for a production claim.

## Required behavior and acceptance

Verify legacy metadata deletion distinctly from physical archive disposal and hold decisions; independent custody must attest any removal.

## Authority and change boundary

Data owns scoped metadata and qualified import/backup coordination. Artifact/custody owners prove bytes, persistence proves publication; accounting effects remain separately authorized.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
