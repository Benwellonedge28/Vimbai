# new: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 80–80](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/lib.rs#L80-L80) at Git blob `9f6bd7bdbac7d713ab168541f5dd68de996f54fb`. [Existing file companion](../../../rust/crates/adapters/database/src/lib.rs.md).

```rust
pub fn new(user_id: impl Into<String>, book_id: impl Into<String>) -> Self
```

## Required behavior and acceptance

Construct scoped reference as data only; it does not authenticate subject or authorize any protected operation.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
