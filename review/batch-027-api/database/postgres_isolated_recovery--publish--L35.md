# publish: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 35–39](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/postgres/isolated_recovery.rs#L35-L39) at Git blob `e2af5582b6bdb7a523b52dc60c6c53987647d02f`. [Existing file companion](../../../rust/crates/adapters/database/src/postgres/isolated_recovery.rs.md).

```rust
pub fn publish(
    target: RecoveryDestination<'_>,
    expected: &Dump,
    verify_before_commit: impl FnOnce(&Dump) -> Result<Value, StoreError>,
) -> Result<Value, StoreError>
```

The exact pinned file has two same-named build-specific declarations, documented separately here. Unix-local publication and the explicit unsupported non-Unix result are not one runtime capability. A lost commit acknowledgement remains unresolved pending original receipt inspection.

## Required behavior and acceptance

Verify endpoint, exact target identity and currently granted publication authority against independently checked isolated archive. Preserve all existing deployment targets on mismatch.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
