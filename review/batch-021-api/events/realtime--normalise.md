# normalise: API preservation contract

**Domain:** events. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 65–65](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/realtime.rs#L65-L65) at Git blob `58a5dadee4f20b9081c31e3f650fdb6665272507`. [Existing file companion](../../../rust/crates/platform/events/src/realtime.rs.md).

```rust
pub fn normalise(event: &Value) -> Value
```

## Required behavior and acceptance

Preserve semantic identity and schema when normalizing valid event; malformed/unqualified data remains ineligible for broadcast.

## Authority and change boundary

Events owns stored events and qualified transport. Owner commitment, recipient delivery and downstream application are independently qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
