# Ownership

This file owns documentary façade coverage for `offline_sync_binding` at exact master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1320. All pinned direct children now have owner-local design companions:

- [checkpoint_binding.rs](checkpoint_binding.rs.md)
- [conflict_binding.rs](conflict_binding.rs.md)
- [metadata_binding.rs](metadata_binding.rs.md)
- [ordering_binding.rs](ordering_binding.rs.md)
- [pull_binding.rs](pull_binding.rs.md)
- [push_binding.rs](push_binding.rs.md)
- [readiness.rs](readiness.rs.md)
- [reconciliation_binding.rs](reconciliation_binding.rs.md)
- [replica_binding.rs](replica_binding.rs.md)
- [service_binding.rs](service_binding.rs.md)
- [snapshot_binding.rs](snapshot_binding.rs.md)

# Does not own

No actual Rust declarations, permissions, authentication, Security policy, network processing, credentials, synchronization effects or financial commitments. Children retain separate owner-reference semantics; no runtime root closure implied.

# Invariants

Every direct child appears in the documentary inventory and independent owner result/receipt status remains distinct from the Sync Server request or transport acknowledgement. Missing/unknown child evidence cannot qualify a successful or authorized effect.

# Integration

```text
Sync Server documentary child contracts
    ↓
offline_sync_binding
    ↓
qualified owner-reference and result consumer
```

# Scalability

No semantic limit is imposed on legitimate scoped reference sets. Work budgets preserve explicit incomplete coverage.

# Determinism

Exact canonical child IDs and source/owner revisions remain stable; child ordering cannot elevate an unknown outcome.

# Resource safety

Safe Rust, bounded synthetic opaque references, no real protected content, network execution or authority decision.

# Errors

Missing companion/owner receipt, context mismatch, unsupported revision and unknown outcome remain distinct.

# Serialization

No independent schema. Typed references, scopes, versions and evidence status remain with underlying approved contracts.

# Testing

Proposed EXT145-SYNC-1320 (NotRun). Synthetic coverage fixture: remove checkpoint_binding.rs.md companion. Expected: exact missing direct child reported and documentary closure incomplete; other children remain unchanged. No runtime or protected-operation qualification performed.
