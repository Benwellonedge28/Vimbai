# list_assets: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 191–197](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/fixed_assets_register.rs#L191-L197) at Git blob `412cb17867ac492d0aae6d1ad4b632494d1c0d81`. [Existing file companion](../../../rust/crates/domains/assets/src/fixed_assets_register.rs.md).

```rust
pub fn list_assets<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    category: Option<&str>,
    status: Option<&str>,
    department: Option<&str>,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Verify scoped pagination with continuation, inactive history and qualified coverage instead of reliance on a fixed cap.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
