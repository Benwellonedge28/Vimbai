# generate_report: API preservation contract

**Domain:** reporting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 65–65](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs#L65-L65) at Git blob `15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1`. [Existing file companion](../../../rust/crates/domains/reporting/src/reports.rs.md).

```rust
pub fn generate_report(payload: &Value) -> Result<Value, StoreError>
```

The verified module explicitly describes this surface as response-only: no report artifact, scheduled work or financial effect is created by this legacy module. Preserve compatibility only as a labelled legacy shape; do not promote that shape to production success.

## Required behavior and acceptance

Observe legacy generated response contract independently from actual effect: require an independently verified artifact before a production release claim.

## Authority and change boundary

Reporting owns definitions, projections and release state; independent source owners prove facts, Documents proves artifact identity and a qualified scheduler proves admitted execution. No implicit external sending.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
