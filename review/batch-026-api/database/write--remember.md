# remember: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 24–29](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/write.rs#L24-L29) at Git blob `04dc40e8ec93f7c924a1f380620931fb4ae7b1dd`. [Existing file companion](../../../rust/crates/adapters/database/src/write.rs.md).

```rust
pub fn remember<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    kind: RecordKind,
    body: Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Preserve stable relation and target identity without inventing a financial receipt from a recorded edge.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
