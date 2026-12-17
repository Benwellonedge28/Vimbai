# record_transaction: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 106–110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fund_accounting.rs#L106-L110) at Git blob `afdd0ac5ca8f77311c256ca206e3696d047d07b0`. [Existing file companion](../../../rust/crates/domains/accounting/src/fund_accounting.rs.md).

```rust
pub fn record_transaction<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Record scoped movement candidate with original evidence and exact currency; no automatic inter-fund transfer or duplicated Ledger posting.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
