# recorded_investment: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 170–174](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow_schedule.rs#L170-L174) at Git blob `a72949d9a81225838ed6cc4fc8b383d80999034c`. [Existing file companion](../../../rust/crates/domains/accounting/src/cash_flow_schedule.rs.md).

```rust
pub fn recorded_investment<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    cash_flow_id: &str,
) -> Result<Money, StoreError>
```

## Required behavior and acceptance

Resolve original recorded investment evidence and eligible date range; do not infer trade execution from projection.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
