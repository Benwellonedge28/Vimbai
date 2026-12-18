# held: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 221–221](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/fake.rs#L221-L221) at Git blob `c7a60ae2d94cf110ccfa5fc751f7ea48a3be95a4`. [Existing file companion](../../../rust/crates/adapters/database/src/fake.rs.md).

```rust
pub fn held(&self, book_id: &str, label: &str) -> Vec<Value>
```

Scripted and memory test adapters provide fixture-level evidence only. Neither qualifies live backend semantics, schema support, recovery or crash consistency.

## Required behavior and acceptance

Check memory fixture scoping for Book and record kind, positive and negative authorization behavior tested separately on production profiles.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
