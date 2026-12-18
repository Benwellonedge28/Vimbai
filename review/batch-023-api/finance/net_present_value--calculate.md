# calculate: API preservation contract

**Domain:** finance. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 63–63](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/net_present_value.rs#L63-L63) at Git blob `39f8335a7b66c7a2095c509f17623c3326f39ad2`. [Existing file companion](../../../rust/crates/domains/finance/src/net_present_value.rs.md).

```rust
pub fn calculate(payload: &Value) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Calculate present value under exact date/rate convention and original cashflow assumptions; no write effect.

## Authority and change boundary

Finance owns analytical observations, recommendations and instrument evidence. No trading, external settlement, custody or accounting commitment inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
