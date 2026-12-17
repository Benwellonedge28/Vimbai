# debtor_balance: API preservation contract

**Domain:** receivables. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 156–160](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs#L156-L160) at Git blob `e08addd3177de0591d7ebdab9902380b06384c83`. [Existing file companion](../../../rust/crates/domains/receivables/src/sales_ledger.rs.md).

```rust
pub fn debtor_balance(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    debtor_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Verify debtor balance per currency with recognized and provisional separate; no fabricated missing balance.

## Authority and change boundary

Receivables owns debtor obligation administration and qualified views; Accounting interprets provisions and the Ledger writer alone proves financial recognition. Do not convert pending/unknown exposure to zero.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
