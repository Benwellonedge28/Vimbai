# roll: API preservation contract

**Domain:** budgeting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 245–250](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/rolling_forecast.rs#L245-L250) at Git blob `c198589a95e3c3965cc610093304da3f42566925`. [Existing file companion](../../../rust/crates/domains/budgeting/src/rolling_forecast.rs.md).

```rust
pub fn roll(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    forecast_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Advance window exactly once under expected revision, preserving prior snapshots and unresolved actual coverage.

## Authority and change boundary

Budgeting owns assumptions, staged plans and approved planning revisions. Actual financial state belongs to independent owners. A scenario or spend-limit check does not authorize payment or financial recognition.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
