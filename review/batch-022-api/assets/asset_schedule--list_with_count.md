# list_with_count: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 58–63](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/asset_schedule.rs#L58-L63) at Git blob `fa28fd538c7431d0f9c9e05f1f7c95272f8ca24f`. [Existing file companion](../../../rust/crates/domains/assets/src/asset_schedule.rs.md).

```rust
pub fn list_with_count<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    category: Option<&str>,
    status: Option<&str>,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List scheduled assets at one cut and verify independent total and visible result counts.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
