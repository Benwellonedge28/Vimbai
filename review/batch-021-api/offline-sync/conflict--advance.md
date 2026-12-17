# advance: API preservation contract

**Domain:** offline-sync. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 196–202](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/conflict.rs#L196-L202) at Git blob `479d8e8f36288a81b9a90d0cb122c6dbf5a5a213`. [Existing file companion](../../../rust/crates/platform/offline-sync/src/conflict.rs.md).

```rust
pub fn advance(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    accepted: &Accepted,
    entry_id: &str,
    now: &Value,
) -> Result<(), StoreError>
```

## Required behavior and acceptance

Advance only from qualified predecessor or fenced checkpoint; unknown earlier operation must not be skipped.

## Authority and change boundary

Offline Sync owns replication bookkeeping, provisional changes and conflict orchestration. Original Book authority, durable financial and storage effects, and current access decisions are separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
