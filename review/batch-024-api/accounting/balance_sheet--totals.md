# totals: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 49–53](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/balance_sheet.rs#L49-L53) at Git blob `5fcb0906191387b70830a61a4b7bcedce502d8b7`. [Existing file companion](../../../rust/crates/domains/accounting/src/balance_sheet.rs.md).

```rust
pub fn totals(
    assets: &[Value],
    liabilities: &[Value],
    equity: &[Value],
) -> Result<Totals, StoreError>
```

## Required behavior and acceptance

Compare exact scoped asset/liability/equity totals and capture missing classifications; an apparently balanced result alone is not proof of coverage.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
