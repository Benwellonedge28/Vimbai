# seed_opening_chart: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 284–288](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/chart.rs#L284-L288) at Git blob `89dd720a678bd1a762a932e4afd01690a7390c31`. [Existing file companion](../../../rust/crates/domains/accounting/src/chart.rs.md).

```rust
pub fn seed_opening_chart<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    tier: &str,
) -> Result<usize, StoreError>
```

## Required behavior and acceptance

Seed opening chart once under exact profile and scope; no overwrite of user chart or financial effects.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
