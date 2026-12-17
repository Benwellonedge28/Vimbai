# historical_rates: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 514–520](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/currency.rs#L514-L520) at Git blob `9c3b784e961a967346b109a45e2ecfe3f73e5d53`. [Existing file companion](../../../rust/crates/domains/banking/src/currency.rs.md).

```rust
pub fn historical_rates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
    query: &Value,
) -> Result<Value, StoreError>
```

Pinned source documents seeded per-Book rates, inverse/cross paths and target currency quantization. These are not proof of a live or independently sourced market rate.

## Required behavior and acceptance

Return complete retained rate series and clearly mark unknown gaps or filtered ranges.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
