# create_dimension: API preservation contract

**Domain:** data. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 38–42](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/warehouse.rs#L38-L42) at Git blob `999406478b47c0d1d79f98dceaa7fd6086e8b78a`. [Existing file companion](../../../rust/crates/domains/data/src/warehouse.rs.md).

```rust
pub fn create_dimension(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module describes dimensions and facts as metadata, uses reported row counts, and does not compute real query results. A descriptor, completed load shape or empty answer does not qualify physical data or evaluated aggregates.

## Required behavior and acceptance

Register dimension descriptor without claiming row storage; preserve declared fields and duplicate-name semantics unless separately migrated.

## Authority and change boundary

Data owns scoped metadata and qualified import/backup coordination. Artifact/custody owners prove bytes, persistence proves publication; accounting effects remain separately authorized.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
