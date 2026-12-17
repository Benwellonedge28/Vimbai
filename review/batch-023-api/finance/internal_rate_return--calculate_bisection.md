# calculate_bisection: API preservation contract

**Domain:** finance. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 160–160](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/internal_rate_return.rs#L160-L160) at Git blob `15966153d58f118cebda1067fca72288add639f8`. [Existing file companion](../../../rust/crates/domains/finance/src/internal_rate_return.rs.md).

```rust
pub fn calculate_bisection(payload: &Value) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Qualify bounded solver convergence settings and nonconvergence versus valid root under multiple-root cases.

## Authority and change boundary

Finance owns analytical observations, recommendations and instrument evidence. No trading, external settlement, custody or accounting commitment inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
