# inventory_valuation: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 43–49](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/inventory.rs#L43-L49) at Git blob `77c955ec1df552491d583cafdcb2c4235c9e56d1`. [Existing file companion](../../../rust/crates/domains/assets/src/inventory.rs.md).

```rust
pub fn inventory_valuation(
    method: ValuationMethod,
    opening_qty: f64,
    opening_inventory: f64,
    purchases: &[Purchase],
    sales: &[Sale],
) -> InventoryOutput
```

The pinned source exposes f64 inputs, uses a two-place rounding helper and describes FIFO/LIFO/weighted-average. The mature contract must compare legacy output separately from an exact, policy-qualified Inventory/Calculations path. A historical float does not become an exact fact by re-encoding.

## Required behavior and acceptance

Keep legacy float/rounded output separate from qualified exact Inventory/Calculations ownership; exercise exact FIFO/LIFO/weighted-average results under explicit authorized method and chronology.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
