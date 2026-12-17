# analyze_transaction: API preservation contract

**Domain:** ledger-services. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 428–428](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/double_entry.rs#L428-L428) at Git blob `3f89c2cd775d69d1e962edc0f2ae17e27e98a1e3`. [Existing file companion](../../../rust/crates/kernel/ledger-services/src/double_entry.rs.md).

```rust
pub fn analyze_transaction(payload: &Value) -> Result<Value, StoreError>
```

The pinned module describes a reference service that does not store its suggested entries. Exact validation remains separate from authority or financial commitment.

## Required behavior and acceptance

Expose supported and unresolved classification evidence; never create effect from inferred mapping.

## Authority and change boundary

Ledger Services is consumer-independent: it prepares, resolves evidence and classifies diagnostics without owning financial invariants or durable writes.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
