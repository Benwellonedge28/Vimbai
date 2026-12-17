# reconcile_control_account: API preservation contract

**Domain:** ledger-services. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 148–153](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/control_account.rs#L148-L153) at Git blob `1394db2749f4ea1afa54514260ba437fffc2a7bd`. [Existing file companion](../../../rust/crates/kernel/ledger-services/src/control_account.rs.md).

```rust
pub fn reconcile_control_account(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    account_type: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare independently qualified counterpart sources at same cut and currency; any diagnostic tolerance does not qualify an exact posting.

## Authority and change boundary

Ledger Services is consumer-independent: it prepares, resolves evidence and classifies diagnostics without owning financial invariants or durable writes.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
