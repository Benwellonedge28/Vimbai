# calculate_provision: API preservation contract

**Domain:** receivables. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 125–129](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/doubtful.rs#L125-L129) at Git blob `257767138becd7e89e7102fc70f744081bd5e1f1`. [Existing file companion](../../../rust/crates/domains/receivables/src/doubtful.rs.md).

```rust
pub fn calculate_provision(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Measure at named exposure cut and verify required population; incomplete evidence is not a zero allowance.

## Authority and change boundary

Receivables owns debtor obligation administration and qualified views; Accounting interprets provisions and the Ledger writer alone proves financial recognition. Do not convert pending/unknown exposure to zero.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
