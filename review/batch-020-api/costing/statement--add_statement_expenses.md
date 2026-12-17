# add_statement_expenses: API preservation contract

**Domain:** costing. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 131–136](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/statement.rs#L131-L136) at Git blob `194a60b49ed279773a6a4488c20585f3d237ca3e`. [Existing file companion](../../../rust/crates/domains/costing/src/statement.rs.md).

```rust
pub fn add_statement_expenses(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    statement_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Bind expenses to exact statement revision while retaining original releases and separate linked corrections.

## Authority and change boundary

Costing owns cost interpretation and historic source links. Common and Calculations own canonical primitives. Inventory and Accounting keep their own authorities. No cost estimate is a financial posting.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
