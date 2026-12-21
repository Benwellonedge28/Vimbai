# Ownership

This file owns documentary façade coverage for `identity_binding` at exact master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1223. All pinned direct children now have owner-local design companions:

- [authentication.rs](authentication.rs.md)
- [credential_reference.rs](credential_reference.rs.md)
- [device_identity.rs](device_identity.rs.md)
- [identity_error.rs](identity_error.rs.md)
- [principal_context.rs](principal_context.rs.md)
- [revocation_binding.rs](revocation_binding.rs.md)
- [service_identity.rs](service_identity.rs.md)
- [session_validation.rs](session_validation.rs.md)
- [step_up_binding.rs](step_up_binding.rs.md)
- [token_validation.rs](token_validation.rs.md)

# Does not own

No actual Rust declarations, permissions, authentication, Security policy, network processing, credentials, synchronization effects or financial commitments. Children retain separate owner-reference semantics; no runtime root closure implied.

# Invariants

Every direct child appears in the documentary inventory and independent owner result/receipt status remains distinct from the Sync Server request or transport acknowledgement. Missing/unknown child evidence cannot qualify a successful or authorized effect.

# Integration

```text
Sync Server documentary child contracts
    ↓
identity_binding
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

Proposed EXT145-SYNC-1223 (NotRun). Synthetic coverage fixture: remove authentication.rs.md companion. Expected: exact missing direct child reported and documentary closure incomplete; other children remain unchanged. No runtime or protected-operation qualification performed.
