# record_retained_earnings: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 643–647](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/company_accounting.rs#L643-L647) at Git blob `f56f0f93defb59bef11e718227414676a5c76279`. [Existing file companion](../../../rust/crates/domains/accounting/src/company_accounting.rs.md).

```rust
pub fn record_retained_earnings<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Reconcile exact retained earnings with authoritative closing cut, rather than overwriting historical report balances.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
