# read: API preservation contract

**Domain:** cache. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 92–97](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs#L92-L97) at Git blob `5ce00fd26668545f7d231eec79de31b47b824f0d`. [Existing file companion](../../../rust/crates/platform/cache/src/cache.rs.md).

```rust
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    key: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Read with matching scope and then a different policy generation; a hit must not preserve revoked disclosure, and a miss is not absence at source.

## Authority and change boundary

Cache holds derivative data only. Authoritative records, access decisions and durable receipts remain with their owners.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
