# check_balance: API preservation contract

**Domain:** ledger-services. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 40–44](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/integrity.rs#L40-L44) at Git blob `9dc421edf3b35635b1f1b3f1f19687354086fcb4`. [Existing file companion](../../../rust/crates/kernel/ledger-services/src/integrity.rs.md).

```rust
pub fn check_balance(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module describes tolerance and caller-provided counts/hash input as diagnostics. Do not promote them to Ledger admission or independent stored-history qualification.

## Required behavior and acceptance

A caller tolerance can label a diagnostic difference only; exact Ledger admission still refuses any supported imbalance.

## Authority and change boundary

Ledger Services is consumer-independent: it prepares, resolves evidence and classifies diagnostics without owning financial invariants or durable writes.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
