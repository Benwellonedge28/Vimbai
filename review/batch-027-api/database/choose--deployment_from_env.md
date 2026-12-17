# deployment_from_env: API preservation contract

**Domain:** database. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 25–25](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/choose.rs#L25-L25) at Git blob `3e5ff34cdc6a5c329a6e2927a19e69ee851732a7`. [Existing file companion](../../../rust/crates/adapters/database/src/choose.rs.md).

```rust
pub fn deployment_from_env() -> Result<GraphHandle, StoreError>
```

The pinned selector documents PostgreSQL as the deployment store with no runtime fallback. Neo4j remains a migration source rather than an alternative deployment writer.

## Required behavior and acceptance

Verify that engine and worker resolve the same approved deployment store. An absent/invalid PostgreSQL profile refuses; a configured migration-only backend cannot become a fallback writer.

## Authority and change boundary

The adapter implements qualified persistence and scoped access. It cannot mint identity, author policy, infer accounting effects or replace independent owner receipts. Backend features must be separately qualified.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
