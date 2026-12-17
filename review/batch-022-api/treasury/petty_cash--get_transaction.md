# get_transaction: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 328–332](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/petty_cash.rs#L328-L332) at Git blob `4a3902ff0ccf4f5ba29384c516581c1af4ded8df`. [Existing file companion](../../../rust/crates/domains/treasury/src/petty_cash.rs.md).

```rust
pub fn get_transaction(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    transaction_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Read original transaction and receipt classifications; inaccessible and missing remain safely distinguishable only under scope.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
