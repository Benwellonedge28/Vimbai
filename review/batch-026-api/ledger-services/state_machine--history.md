# history: API preservation contract

**Domain:** ledger-services. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 137–141](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs#L137-L141) at Git blob `d190edff79aeff396e4b1fb5537d848d532a2e98`. [Existing file companion](../../../rust/crates/kernel/ledger-services/src/state_machine.rs.md).

```rust
pub fn history(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    doc_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List original immutable transitions and separately qualified owner outcome; no retroactive history rewrite.

## Authority and change boundary

Ledger Services is consumer-independent: it prepares, resolves evidence and classifies diagnostics without owning financial invariants or durable writes.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
