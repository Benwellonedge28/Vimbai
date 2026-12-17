# amounts: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 167–167](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/read.rs#L167-L167) at Git blob `61bd5cec5ca0764d827818e956d5c4b5fbe44e42`. [Existing file companion](../../../rust/crates/adapters/database/src/read.rs.md).

```rust
pub fn amounts(payload: &Value, key: &str) -> Result<Vec<vimbai_common::Money>, StoreError>
```

## Required behavior and acceptance

Aggregate source amounts only with typed exact values and consistent currency; reject invalid members deliberately.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
