# Ownership

This file owns the proposed coordination family facade for Sync Server at `rust/apps/sync-server/src/coordination/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1467`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `api_server.rs.md` — master line 1468.
- `local_runtime.rs.md` — master line 1469.
- `worker.rs.md` — master line 1470.
- `store_move.rs.md` — master line 1471.
- `maintenance_barrier.rs.md` — master line 1472.
- `migration_barrier.rs.md` — master line 1473.
- `deployment_transition.rs.md` — master line 1474.
- `compatibility_transition.rs.md` — master line 1475.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
coordination/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates api server, local runtime, worker, store move, maintenance barrier, migration barrier, deployment transition, compatibility transition and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the coordination child manifest with `api_server` present and `compatibility_transition` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
