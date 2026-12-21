# Ownership

This file owns the proposed storage binding family facade for Sync Server at `rust/apps/sync-server/src/storage_binding/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1383`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `store_reference.rs.md` — master line 1384.
- `backend_selection_binding.rs.md` — master line 1385.
- `connection_binding.rs.md` — master line 1386.
- `capability_binding.rs.md` — master line 1387.
- `durability_binding.rs.md` — master line 1388.
- `transaction_binding.rs.md` — master line 1389.
- `readiness.rs.md` — master line 1390.
- `recovery_binding.rs.md` — master line 1391.
- `shutdown.rs.md` — master line 1392.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
storage_binding/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates store reference, backend selection binding, connection binding, capability binding, durability binding, transaction binding, readiness, recovery binding, shutdown and keeps child scope and provenance apparent.

# Scalability

No semantic limit is imposed on the count of child reference records. The declared facade is an interface grouping, not a limit on workloads or deployment scale.

# Determinism

Child membership and owner-revision identity determine the documentary aggregate; iteration order cannot substitute for completeness or change child identity.

# Resource safety

The facade contains no runtime, connection pool, network listener, or secret state. Record views rely on owner-managed resources and explicit completeness.

# Errors

A missing child descriptor, conflicting owner observations, or unknown revision produces a distinct unqualified aggregate. A complete set of design paths is not a runtime Pass.

# Serialization

Keep owner-defined reference envelopes and their schema revisions distinct; the facade does not create canonical wire encodings or independent persistence records.

# Testing

Proposed synthetic case (NotRun): provide the storage binding child manifest with `store_reference` present and `shutdown` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
