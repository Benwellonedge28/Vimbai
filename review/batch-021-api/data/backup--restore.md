# restore: API preservation contract

**Domain:** data. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 119–124](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs#L119-L124) at Git blob `6881bcf863681d3e32d998e9c5644c944bbe2523`. [Existing file companion](../../../rust/crates/domains/data/src/backup.rs.md).

```rust
pub fn restore(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    backup_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module describes metadata registration, not archiving; its checksum covers backup identity rather than archived bytes. Independently verified archive bytes and isolated restore evidence are required for a production claim.

## Required behavior and acceptance

Require isolated restore evidence and verified readback before publication; an empty outcome or state label is not a live restore.

## Authority and change boundary

Data owns scoped metadata and qualified import/backup coordination. Artifact/custody owners prove bytes, persistence proves publication; accounting effects remain separately authorized.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
