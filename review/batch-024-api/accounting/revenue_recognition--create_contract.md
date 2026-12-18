# create_contract: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 145–149](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs#L145-L149) at Git blob `a32435b6e21d9f6351c3a9052b122ceaac45dd79`. [Existing file companion](../../../rust/crates/domains/accounting/src/revenue_recognition.rs.md).

```rust
pub fn create_contract<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Create contract accounting view with exact obligation references and corresponding domain owner proof; no signing or commitment by staging.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
