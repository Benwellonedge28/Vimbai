# restore: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 470–470](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs#L470-L470) at Git blob `460719f631875ef8d0f735d6a12f91d8787c3a35`. [Existing file companion](../../../rust/crates/adapters/database/src/dump.rs.md).

```rust
pub fn restore<G: Graph + ?Sized>(&self, graph: &G) -> Result<Restored, StoreError>
```

The pinned module stores records and edges as written rather than rebuilding them from contemporary rules. Verify actual retained inventory and separately qualify completeness.

## Required behavior and acceptance

Restore privately and qualify independent readback before target publication; no state claim from a partial load.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
