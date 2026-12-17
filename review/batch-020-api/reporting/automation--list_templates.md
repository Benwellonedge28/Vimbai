# list_templates: API preservation contract

**Domain:** reporting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 207–211](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/automation.rs#L207-L211) at Git blob `c1843fbcebe8aa3251f59271d4ce688c00af5fed`. [Existing file companion](../../../rust/crates/domains/reporting/src/automation.rs.md).

```rust
pub fn list_templates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List inactive and active templates at one authorized cut; no cross-Book leakage.

## Authority and change boundary

Reporting owns definitions, projections and release state; independent source owners prove facts, Documents proves artifact identity and a qualified scheduler proves admitted execution. No implicit external sending.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
