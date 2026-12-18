# cash_forecast: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 227–232](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_management.rs#L227-L232) at Git blob `db2acd5562449edfea3bf16a0e655a5611462859`. [Existing file companion](../../../rust/crates/domains/treasury/src/treasury_management.rs.md).

```rust
pub fn cash_forecast(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    company_id: &str,
    query: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Forecast from named historical window and explicit assumptions; preserve projection and observed activity distinction.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
