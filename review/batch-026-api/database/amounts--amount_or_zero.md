# amount_or_zero: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 36–36](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/amounts.rs#L36-L36) at Git blob `9c6bebdd66840bbac5332aa00a9a12ca4c80386f`. [Existing file companion](../../../rust/crates/adapters/database/src/amounts.rs.md).

```rust
pub fn amount_or_zero(payload: &Value, key: &str) -> Result<Money, StoreError>
```

## Required behavior and acceptance

Allow zero only when the named input contract explicitly permits absent optional input; malformed never becomes zero.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
