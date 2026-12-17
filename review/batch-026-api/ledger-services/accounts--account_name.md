# account_name: API preservation contract

**Domain:** ledger-services. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 101–101](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/accounts.rs#L101-L101) at Git blob `0c1095bf4a6a1afec5b743d2c035939508cac752`. [Existing file companion](../../../rust/crates/kernel/ledger-services/src/accounts.rs.md).

```rust
pub fn account_name(account: &Value) -> String
```

## Required behavior and acceptance

Read account display name as metadata only; exact account identity remains distinct.

## Authority and change boundary

Ledger Services is consumer-independent: it prepares, resolves evidence and classifies diagnostics without owning financial invariants or durable writes.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
