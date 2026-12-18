# recognise_revenue: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 195–202](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs#L195-L202) at Git blob `a32435b6e21d9f6351c3a9052b122ceaac45dd79`. [Existing file companion](../../../rust/crates/domains/accounting/src/revenue_recognition.rs.md).

```rust
pub fn recognise_revenue<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    contract_id: &str,
    obligation_id: &str,
    asked: &Money,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Recognize one exact eligible revision and period through the accounting writer path, retaining original intent on ambiguous result.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
