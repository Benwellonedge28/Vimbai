# apportion: API preservation contract

**Domain:** costing. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 125–130](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/basis_apportionment.rs#L125-L130) at Git blob `fb63f1a0b27fa15d5789731628611e28a5be899f`. [Existing file companion](../../../rust/crates/domains/costing/src/basis_apportionment.rs.md).

```rust
pub fn apportion<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    index: usize,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Apportion with equal ties and residual; preserve exact conserving result and qualified rounding policy.

## Authority and change boundary

Costing owns cost interpretation and historic source links. Common and Calculations own canonical primitives. Inventory and Accounting keep their own authorities. No cost estimate is a financial posting.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
