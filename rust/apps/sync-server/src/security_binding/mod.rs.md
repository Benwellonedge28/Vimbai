# Ownership

This file owns documentary façade coverage for `security_binding` at exact master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1262. All pinned direct children now have owner-local design companions:

- [audit_evidence.rs](audit_evidence.rs.md)
- [data_classification.rs](data_classification.rs.md)
- [incident_binding.rs](incident_binding.rs.md)
- [integrity_binding.rs](integrity_binding.rs.md)
- [key_reference.rs](key_reference.rs.md)
- [quarantine.rs](quarantine.rs.md)
- [redaction.rs](redaction.rs.md)
- [replay_protection_binding.rs](replay_protection_binding.rs.md)
- [request_authorisation.rs](request_authorisation.rs.md)
- [revocation.rs](revocation.rs.md)
- [security_context.rs](security_context.rs.md)
- [transport_policy.rs](transport_policy.rs.md)
- [zero_trust_binding.rs](zero_trust_binding.rs.md)

# Does not own

No actual Rust declarations, permissions, authentication, Security policy, network processing, credentials, synchronization effects or financial commitments. Children retain separate owner-reference semantics; no runtime root closure implied.

# Invariants

Every direct child appears in the documentary inventory and independent owner result/receipt status remains distinct from the Sync Server request or transport acknowledgement. Missing/unknown child evidence cannot qualify a successful or authorized effect.

# Integration

```text
Sync Server documentary child contracts
    ↓
security_binding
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

Proposed EXT145-SYNC-1262 (NotRun). Synthetic coverage fixture: remove audit_evidence.rs.md companion. Expected: exact missing direct child reported and documentary closure incomplete; other children remain unchanged. No runtime or protected-operation qualification performed.
