# state: API preservation contract

**Domain:** events. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 150–150](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/sockets.rs#L150-L150) at Git blob `142cf77581848e119d2106f77052f6bd6b341202`. [Existing file companion](../../../rust/crates/platform/events/src/sockets.rs.md).

```rust
pub fn state(&self) -> RelayState
```

## Required behavior and acceptance

Read exact current relay state; distinguish uninitialized from the last authorized observed state.

## Authority and change boundary

Events owns stored events and qualified transport. Owner commitment, recipient delivery and downstream application are independently qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
