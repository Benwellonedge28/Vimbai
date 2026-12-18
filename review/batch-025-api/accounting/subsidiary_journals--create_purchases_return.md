# create_purchases_return: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 1231–1235](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/subsidiary_journals.rs#L1231-L1235) at Git blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. [Existing file companion](../../../rust/crates/domains/accounting/src/subsidiary_journals.rs.md).

```rust
pub fn create_purchases_return(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned source documents fixed chart role numbers on legacy routes. Source documents and linked posting evidence must be preserved, but fixed account-number compatibility is not an alternate Accounting policy or ledger.

## Required behavior and acceptance

Keep original purchase evidence and independently verified correction; do not create an unqualified effect on return staging.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
