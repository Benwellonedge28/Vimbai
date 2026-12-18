# get_feed_transaction: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 479–483](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs#L479-L483) at Git blob `d65bf5fb2b7a37bfc27dc43a9179c220147292fe`. [Existing file companion](../../../rust/crates/domains/banking/src/bank_feed.rs.md).

```rust
pub fn get_feed_transaction(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    transaction_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Resolve exact observation revision and qualification, not synthesized latest same-amount item.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
