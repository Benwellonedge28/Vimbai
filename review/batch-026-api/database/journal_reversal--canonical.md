# canonical: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 35–35](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_reversal.rs#L35-L35) at Git blob `f8788b5a1f2f4662cbc352bc40776b456e0f3059`. [Existing file companion](../../../rust/crates/adapters/database/src/journal_reversal.rs.md).

```rust
pub fn canonical(&self, posting: &Value) -> Result<Vec<u8>, StoreError>
```

## Required behavior and acceptance

Bind reversal intent to exact original identity, canonical payload format and admitted scope; incompatible encodings retain provenance.

## Authority and change boundary

Storage owns qualified scoped persistence and independently observable effects. Generic record writes, snapshots and stale permission evidence by themselves do not establish financial commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
