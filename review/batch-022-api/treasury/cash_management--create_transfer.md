# create_transfer: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 91–95](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/cash_management.rs#L91-L95) at Git blob `3f86000b0df2760c5d7686cdd06114266dbc4586`. [Existing file companion](../../../rust/crates/domains/treasury/src/cash_management.rs.md).

```rust
pub fn create_transfer(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module describes internal Book-visible balance movement and a completed local record. That state is not evidence of an external payment or settlement.

## Required behavior and acceptance

Treat internal Book balance movement separately from money transfer rails; verify source minimum and both record effects or neither at target qualified boundary.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
