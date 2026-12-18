# settle_foreign: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 89–93](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_settlement.rs#L89-L93) at Git blob `c68fd16c731f9fb9084ce776e5283556419a0714`. [Existing file companion](../../../rust/crates/domains/accounting/src/fx_settlement.rs.md).

```rust
pub fn settle_foreign(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compute/store only allowed accounting representation of external settlement; retain exact original amounts, quote and separate effect proof.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
