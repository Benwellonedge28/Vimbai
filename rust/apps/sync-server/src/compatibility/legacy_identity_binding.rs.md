# Ownership

This file owns the proposed descriptive interface compatibility/legacy_identity_binding.rs at rust/apps/sync-server/src/compatibility/legacy_identity_binding.rs. Exact master rust/apps/sync-server/SYNC-SERVER-DESIGN.md line 1643, byte-verified pinned f92f21c. LegacyIdentityReferenceDescription {legacy_identity_descriptor_ref, target_PlatformIdentity_contract_ref, scope_edition, reported_state}

# Does not own

This Sync Server contract describes inert owner-attributed references only. It does not own actual administration, permissions, authentication, protected telemetry, credentials, configuration, network listeners, storage/financial effects, migration, event transport, fault recovery mechanisms or live operations. Each authoritative owner retains actual effects.

# Invariants

- Platform Identity owns credential/auth semantics; legacy compatibility does not preserve insecure behavior as authority or supply credentials.
- Scope, contract edition and owner observation remain explicit; missing observations cannot be converted into Pass.
- Documentary qualification is distinct from runtime behavior and operational authority.

# Integration

```text
fictional owner-attributed compatibility observation description
    ↓
legacy_identity_binding proposed Sync Server interface
    ↓
scope/evidence review consumer
```

This is a descriptor-only boundary, with no actual host, network, provider, data or policy operation.

# Scalability

No semantic limit is imposed on the number of independent scoped compatibility observation descriptions. Runtime and relevant authoritative owners govern actual resource budgets and scheduling; no business capacity claim is made.

# Determinism

Identical synthetic descriptor edition, owner scope and reported state produce identical documentary meaning. Unknown, NotRun and reported outcomes remain separate; different scopes cannot be merged merely by matching labels.

# Resource safety

Use only invented metadata labels, no actual logs, telemetry, network endpoints, financial payloads, user records, credentials, configuration values, admin operations or external communication.

# Errors

Missing owner observation, edition mismatch, scope mismatch or unavailable result remains distinct unresolved/NotRun/owner-reported failure. Never infer actual permissions, request success, durable failure or complete readiness from this interface.

# Serialization

Illustrative reference/state fields in Ownership retain edition, scope, owner attribution and explicit missing/Unknown status. No actual wire schema, credential material, payload, logging format or config values defined.

# Testing

Proposed synthetic case SYNC145-1643 — NotRun: Mock L1 references target I1-v1 but evidence Unknown; no verified access. This qualifies the abstract scoped-interface distinction only; no actual execution, telemetry collection, authority or operations.
