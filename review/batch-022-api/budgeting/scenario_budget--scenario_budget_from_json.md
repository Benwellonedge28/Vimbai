# scenario_budget_from_json: API preservation contract

**Domain:** budgeting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 129–129](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_budget.rs#L129-L129) at Git blob `6b20ef93cb63b1db1444e4401f14366521cff8be`. [Existing file companion](../../../rust/crates/domains/budgeting/src/scenario_budget.rs.md).

```rust
pub fn scenario_budget_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String>
```

## Required behavior and acceptance

Decode JSON exactly and reject unknown driver meaning instead of implicitly zeroing the driver.

## Authority and change boundary

Budgeting owns assumptions, staged plans and approved planning revisions. Actual financial state belongs to independent owners. A scenario or spend-limit check does not authorize payment or financial recognition.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
