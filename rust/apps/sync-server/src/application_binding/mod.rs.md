# Ownership

This file owns documentary façade coverage for `application_binding` at exact master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1302. All pinned direct children now have owner-local design companions:

- [application_context.rs](application_context.rs.md)
- [cancellation_binding.rs](cancellation_binding.rs.md)
- [operation_registry.rs](operation_registry.rs.md)
- [request_dispatch.rs](request_dispatch.rs.md)
- [result_binding.rs](result_binding.rs.md)
- [service_readiness.rs](service_readiness.rs.md)
- [use_case_binding.rs](use_case_binding.rs.md)

# Does not own

No actual Rust declarations, permissions, authentication, Security policy, network processing, credentials, synchronization effects or financial commitments. Children retain separate owner-reference semantics; no runtime root closure implied.

# Invariants

Every direct child appears in the documentary inventory and independent owner result/receipt status remains distinct from the Sync Server request or transport acknowledgement. Missing/unknown child evidence cannot qualify a successful or authorized effect.

# Integration

```text
Sync Server documentary child contracts
    ↓
application_binding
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

Proposed EXT145-SYNC-1302 (NotRun). Synthetic coverage fixture: remove application_context.rs.md companion. Expected: exact missing direct child reported and documentary closure incomplete; other children remain unchanged. No runtime or protected-operation qualification performed.
