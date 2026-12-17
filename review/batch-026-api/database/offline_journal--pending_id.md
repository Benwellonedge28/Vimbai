# pending_id: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 44–44](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/offline_journal.rs#L44-L44) at Git blob `77653b59d00c62b012d368e0f429e4ee0d049b00`. [Existing file companion](../../../rust/crates/adapters/database/src/offline_journal.rs.md).

```rust
pub fn pending_id(scope: &BookScope, device: &str, lease: &str, sequence: u64) -> String
```

## Required behavior and acceptance

Derive stable pending identity for original scoped device, lease and sequence; equivalent retry preserves identity.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
