# membership_for: API preservation contract

**Domain:** offline-sync. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 85–89](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs#L85-L89) at Git blob `0cdf819f18d2d3b6d4271f3543609cdae732451d`. [Existing file companion](../../../rust/crates/platform/offline-sync/src/sync.rs.md).

```rust
pub fn membership_for(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    user_id: &str,
) -> Result<Option<Value>, StoreError>
```

## Required behavior and acceptance

Read current scoped grant evidence and preserve absent/revoked distinctions and freshness.

## Authority and change boundary

Offline Sync owns replication bookkeeping, provisional changes and conflict orchestration. Original Book authority, durable financial and storage effects, and current access decisions are separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
