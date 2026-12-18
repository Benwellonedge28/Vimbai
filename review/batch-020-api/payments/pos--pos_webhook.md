# pos_webhook: API preservation contract

**Domain:** payments. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 498–503](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L498-L503) at Git blob `52535a2b70d4059bdc9a0938462cbfff880f1788`. [Existing file companion](../../../rust/crates/domains/payments/src/pos.rs.md).

```rust
pub fn pos_webhook(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    pos_type: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Qualify authorized observation intake, preserving original identity; no unsettled external financial action.

## Authority and change boundary

This is a non-custodial observation and reconciliation boundary. Recording, accepting, synchronizing and applying are separate. No payment execution or funds transfer may be inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
