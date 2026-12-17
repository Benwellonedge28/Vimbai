# distribute_report: API preservation contract

**Domain:** reporting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 240–245](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/distribution.rs#L240-L245) at Git blob `1d06607a1d1dadfcc2aed94b216de9d8c474913c`. [Existing file companion](../../../rust/crates/domains/reporting/src/distribution.rs.md).

```rust
pub fn distribute_report(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    subscription_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare qualified artifact with absent artifact or stale audience and prove neither unavailable case causes external send.

## Authority and change boundary

Reporting owns definitions, projections and release state; independent source owners prove facts, Documents proves artifact identity and a qualified scheduler proves admitted execution. No implicit external sending.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
