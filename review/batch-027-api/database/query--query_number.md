# query_number: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 13–13](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/query.rs#L13-L13) at Git blob `9fed6c8c72c082522199ad541cecad4e81983eda`. [Existing file companion](../../../rust/crates/adapters/database/src/query.rs.md).

```rust
pub fn query_number(query: &Value, key: &str, fallback: i64) -> i64
```

## Required behavior and acceptance

Parse explicit numeric option with type/range and documented fallback; malformed or absent metadata cannot silently grant broader scope.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
