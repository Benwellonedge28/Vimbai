# get_asset: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 100–104](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/intangible_assets.rs#L100-L104) at Git blob `111fbb15180272cc7a8b0aa7becdef0d70cacfb8`. [Existing file companion](../../../rust/crates/domains/assets/src/intangible_assets.rs.md).

```rust
pub fn get_asset<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    asset_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Read exact historical asset/version rather than later best match.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
