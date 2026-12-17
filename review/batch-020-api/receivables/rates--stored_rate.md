# stored_rate: API preservation contract

**Domain:** receivables. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 41–41](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/rates.rs#L41-L41) at Git blob `1aa8a88ccaa259d8879d48aa6ec32e46683d5e41`. [Existing file companion](../../../rust/crates/domains/receivables/src/rates.rs.md).

```rust
pub fn stored_rate(record: &Value, key: &str, fallback: &str) -> Result<Money, StoreError>
```

## Required behavior and acceptance

Compare valid stored rate against malformed or missing rate; a fallback must be intentional and documented.

## Authority and change boundary

Receivables owns debtor obligation administration and qualified views; Accounting interprets provisions and the Ledger writer alone proves financial recognition. Do not convert pending/unknown exposure to zero.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
