# record_fact: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 303–307](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/facts.rs#L303-L307) at Git blob `a695b39eb030e78d169dd4c7f938b6527d2e79a0`. [Existing file companion](../../../rust/crates/domains/accounting/src/facts.rs.md).

```rust
pub fn record_fact<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module explicitly distinguishes inert rehearsal from posting and describes refusing absent/ambiguous account matching. The target must preserve that distinction; rehearsal output is neither item acceptance nor Ledger commitment.

## Required behavior and acceptance

Test unambiguous Book-defined classification and ambiguous/no match against inert rehearsal; durable posting still requires the qualified journal owner receipt.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
