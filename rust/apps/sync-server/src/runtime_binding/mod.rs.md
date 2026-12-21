# Ownership

This file owns the proposed runtime binding family facade for Sync Server at `rust/apps/sync-server/src/runtime_binding/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1403`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `runtime_context.rs.md` — master line 1404.
- `bootstrap_binding.rs.md` — master line 1405.
- `workload_registration.rs.md` — master line 1406.
- `execution_binding.rs.md` — master line 1407.
- `concurrency_binding.rs.md` — master line 1408.
- `resource_policy_binding.rs.md` — master line 1409.
- `backpressure_binding.rs.md` — master line 1410.
- `cancellation_binding.rs.md` — master line 1411.
- `deadline_binding.rs.md` — master line 1412.
- `supervision_binding.rs.md` — master line 1413.
- `shutdown_binding.rs.md` — master line 1414.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
runtime_binding/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates runtime context, bootstrap binding, workload registration, execution binding, concurrency binding, resource policy binding, backpressure binding, cancellation binding, deadline binding, supervision binding, shutdown binding and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the runtime binding child manifest with `runtime_context` present and `shutdown_binding` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
