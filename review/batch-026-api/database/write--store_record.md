# store_record: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 13–18](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/write.rs#L13-L18) at Git blob `04dc40e8ec93f7c924a1f380620931fb4ae7b1dd`. [Existing file companion](../../../rust/crates/adapters/database/src/write.rs.md).

```rust
pub fn store_record<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    kind: RecordKind,
    body: Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Persist scoped record and required relationship consistently or return explicit no-effect/unknown; inspect independent owner state.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
