# impairment_test: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 189–194](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/disposal_groups.rs#L189-L194) at Git blob `58049612459fc62c38eabf604c2b8b079bd4a730`. [Existing file companion](../../../rust/crates/domains/assets/src/disposal_groups.rs.md).

```rust
pub fn impairment_test<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    group_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Assess impairment against qualified valuation evidence and allocations; simulation cannot record recognition.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
