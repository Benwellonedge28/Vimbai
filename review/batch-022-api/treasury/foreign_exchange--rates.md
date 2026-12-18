# rates: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 59–59](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/foreign_exchange.rs#L59-L59) at Git blob `d0d8d86c7c82020fdcf38997c86cfb71c3a652ca`. [Existing file companion](../../../rust/crates/domains/treasury/src/foreign_exchange.rs.md).

```rust
pub fn rates() -> Value
```

The pinned module explicitly uses its own fixed USD-based rate table and represents amounts and rates with different presentation precision. Keep any legacy assumption labelled and separate from current, authoritative quote evidence.

## Required behavior and acceptance

Label fixed table as legacy—not live market data—and qualify provider identity, observation time and rate direction for active estimates.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
