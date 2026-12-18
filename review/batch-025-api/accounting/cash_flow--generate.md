# generate: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 127–131](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow.rs#L127-L131) at Git blob `b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f`. [Existing file companion](../../../rust/crates/domains/accounting/src/cash_flow.rs.md).

```rust
pub fn generate<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Build exact classified cash-flow projection at declared scope/cut; reconcile independently and keep noncash and incomplete coverage explicit.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
