# append_prepayment_release: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 2810–2817](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/lib.rs#L2810-L2817) at Git blob `9f6bd7bdbac7d713ab168541f5dd68de996f54fb`. [Existing file companion](../../../rust/crates/adapters/database/src/lib.rs.md).

```rust
pub fn append_prepayment_release(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        prepayment_id: String,
        period: String,
    ) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Release only the exact eligible prepaid residual and immutable schedule identity; stale/repeated attempt preserves committed prior outcome.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
