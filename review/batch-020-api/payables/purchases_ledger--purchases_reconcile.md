# purchases_reconcile: API preservation contract

**Domain:** payables. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 305–308](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs#L305-L308) at Git blob `09370238ad9837788e6b59136d6009787599f39f`. [Existing file companion](../../../rust/crates/domains/payables/src/purchases_ledger.rs.md).

```rust
pub fn purchases_reconcile(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare independent AP and journal authorities and separately surface timing/exposure differences.

## Authority and change boundary

Payables owns obligation administration and qualified views; financial balances, commitment and receipts remain authoritative at the qualified Ledger writer. An approved claim is not a settlement.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
