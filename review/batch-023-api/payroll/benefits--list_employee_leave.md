# list_employee_leave: API preservation contract

**Domain:** payroll. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 242–247](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payroll/src/benefits.rs#L242-L247) at Git blob `517cf4a491b31761fe3e82abc00bd51f0fc2312d`. [Existing file companion](../../../rust/crates/domains/payroll/src/benefits.rs.md).

```rust
pub fn list_employee_leave(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    employee_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

Pinned source documents running leave balances based on previous accrual and exact movement. Require ordered, scoped update evidence, without reclassifying accrued leave as posted payroll.

## Required behavior and acceptance

List exact scoped leave history with separate type and effective-cut filters; no inference from missing row.

## Authority and change boundary

Payroll owns qualified worker, plan and benefit/leave facts with protected scope. Accounting and the Ledger writer own postings; no disbursement authority inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
