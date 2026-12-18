# from_verified_evidence: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 92–96](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs#L92-L96) at Git blob `55cef9dfd2b23203a041e7370e107d1e6f88bc9f`. [Existing file companion](../../../rust/crates/adapters/database/src/journal_admission.rs.md).

```rust
pub fn from_verified_evidence(
        scope: &BookScope,
        identity: [JournalRecordFence; 2],
        tenancy: [JournalRecordFence; 2],
    ) -> Result<Self, StoreError>
```

## Required behavior and acceptance

Require independently verified scoped admission; wrapping evidence does not issue authorization or prove commitment.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
