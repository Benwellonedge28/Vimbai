# list_performance: API preservation contract

**Domain:** finance. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 205–210](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/investment_monitoring.rs#L205-L210) at Git blob `0266c6e0f9edd74b7654718a02920d3ebcd78370`. [Existing file companion](../../../rust/crates/domains/finance/src/investment_monitoring.rs.md).

```rust
pub fn list_performance(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    portfolio_id: &str,
    query: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Read past performance with original basis and no inference of future performance.

## Authority and change boundary

Finance owns analytical observations, recommendations and instrument evidence. No trading, external settlement, custody or accounting commitment inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
