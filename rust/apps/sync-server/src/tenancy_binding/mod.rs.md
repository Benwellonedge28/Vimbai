# Ownership

This file owns documentary façade coverage for `tenancy_binding` at exact master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1284. All pinned direct children now have owner-local design companions:

- [authority_transition.rs](authority_transition.rs.md)
- [book_context.rs](book_context.rs.md)
- [isolation_binding.rs](isolation_binding.rs.md)
- [membership_context.rs](membership_context.rs.md)
- [organisation_context.rs](organisation_context.rs.md)
- [ownership_binding.rs](ownership_binding.rs.md)
- [scope_validation.rs](scope_validation.rs.md)

# Does not own

No actual Rust declarations, permissions, authentication, Security policy, network processing, credentials, synchronization effects or financial commitments. Children retain separate owner-reference semantics; no runtime root closure implied.

# Invariants

Every direct child appears in the documentary inventory and independent owner result/receipt status remains distinct from the Sync Server request or transport acknowledgement. Missing/unknown child evidence cannot qualify a successful or authorized effect.

# Integration

```text
Sync Server documentary child contracts
    ↓
tenancy_binding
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

Proposed EXT145-SYNC-1284 (NotRun). Synthetic coverage fixture: remove authority_transition.rs.md companion. Expected: exact missing direct child reported and documentary closure incomplete; other children remain unchanged. No runtime or protected-operation qualification performed.
