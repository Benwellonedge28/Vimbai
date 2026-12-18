# calculate: API preservation contract

**Domain:** finance. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 120–120](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/internal_rate_return.rs#L120-L120) at Git blob `15966153d58f118cebda1067fca72288add639f8`. [Existing file companion](../../../rust/crates/domains/finance/src/internal_rate_return.rs.md).

```rust
pub fn calculate(payload: &Value) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare exact declared cashflow sign convention and date basis; no root must be different from zero return.

## Authority and change boundary

Finance owns analytical observations, recommendations and instrument evidence. No trading, external settlement, custody or accounting commitment inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
