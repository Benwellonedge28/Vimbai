# create_exchange_rate: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 455–459](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/currency.rs#L455-L459) at Git blob `9c3b784e961a967346b109a45e2ecfe3f73e5d53`. [Existing file companion](../../../rust/crates/domains/banking/src/currency.rs.md).

```rust
pub fn create_exchange_rate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

Pinned source documents seeded per-Book rates, inverse/cross paths and target currency quantization. These are not proof of a live or independently sourced market rate.

## Required behavior and acceptance

Register quote with explicit validity, direction and evidence; record manual provenance separate from verified external observations.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
