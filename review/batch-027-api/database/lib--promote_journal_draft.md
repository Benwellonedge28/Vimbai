# promote_journal_draft: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 2574–2581](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/lib.rs#L2574-L2581) at Git blob `9f6bd7bdbac7d713ab168541f5dd68de996f54fb`. [Existing file companion](../../../rust/crates/adapters/database/src/lib.rs.md).

```rust
pub fn promote_journal_draft(
        &self,
        scope: &BookScope,
        draft: &Value,
        fields: &Value,
        lines: &[Value],
        unique_reference: bool,
    ) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Promote only exact unchanged eligible draft under current scope and revision; preserve draft lineage and inspect durable receipt as independent witness.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
