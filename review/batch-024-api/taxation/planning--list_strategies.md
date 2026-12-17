# list_strategies: API preservation contract

**Domain:** taxation. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 63–66](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/planning.rs#L63-L66) at Git blob `896baea4116c142ae1fd44278b7bee5b1b515378`. [Existing file companion](../../../rust/crates/domains/taxation/src/planning.rs.md).

```rust
pub fn list_strategies<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List dated planning revisions, excluding unauthorized source facts and retaining rejected scenarios.

## Authority and change boundary

Taxation owns qualified scoped determinations and local evidence. Authority acknowledgements, posting receipts and external settlement remain separately witnessed; no filing or payment initiation.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
