# variance: API preservation contract

**Domain:** budgeting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 256–261](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/budget_register.rs#L256-L261) at Git blob `ef98c9ffabfc323e0ebe5fc8fcd027ca60a6855a`. [Existing file companion](../../../rust/crates/domains/budgeting/src/budget_register.rs.md).

```rust
pub fn variance<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    budget_id: &str,
    spent: &BTreeMap<String, Money>,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare planned amount to independently qualified actuals under same cut and classification; missing actuals not zero.

## Authority and change boundary

Budgeting owns assumptions, staged plans and approved planning revisions. Actual financial state belongs to independent owners. A scenario or spend-limit check does not authorize payment or financial recognition.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
