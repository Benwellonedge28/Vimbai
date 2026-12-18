# rolling_forecast: API preservation contract

**Domain:** budgeting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 386–386](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/master_budget.rs#L386-L386) at Git blob `c4d0e019aed53b7a6cfb189779e50e40486b05f4`. [Existing file companion](../../../rust/crates/domains/budgeting/src/master_budget.rs.md).

```rust
pub fn rolling_forecast(payload: &Value) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Advance forecast window while preserving old horizon and locked actuals; require versioned assumptions for changed projections.

## Authority and change boundary

Budgeting owns assumptions, staged plans and approved planning revisions. Actual financial state belongs to independent owners. A scenario or spend-limit check does not authorize payment or financial recognition.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
