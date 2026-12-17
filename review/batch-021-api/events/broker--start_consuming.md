# start_consuming: API preservation contract

**Domain:** events. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 79–82](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/broker.rs#L79-L82) at Git blob `f38bab0c9dcb361c7dc882c02bc960f8bb6cfa07`. [Existing file companion](../../../rust/crates/platform/events/src/broker.rs.md).

```rust
pub fn start_consuming<F>(url: String, carry: F)
where
    F: Fn(Value) + Send + Sync + 'static,
```

## Required behavior and acceptance

Establish relay status only after qualified consumer binding; disconnect changes health without reversing local storage.

## Authority and change boundary

Events owns stored events and qualified transport. Owner commitment, recipient delivery and downstream application are independently qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
