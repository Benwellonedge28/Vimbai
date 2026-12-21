# Ownership

This file owns the proposed resources family facade for Sync Server at `rust/apps/sync-server/src/resources/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1486`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `workload_classification.rs.md` — master line 1487.
- `resource_requirements.rs.md` — master line 1488.
- `resource_policy_reference.rs.md` — master line 1489.
- `connection_budget_binding.rs.md` — master line 1490.
- `memory_budget_binding.rs.md` — master line 1491.
- `transfer_budget_binding.rs.md` — master line 1492.
- `storage_pressure_binding.rs.md` — master line 1493.
- `overload_response.rs.md` — master line 1494.
- `resource_report.rs.md` — master line 1495.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
resources/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates workload classification, resource requirements, resource policy reference, connection budget binding, memory budget binding, transfer budget binding, storage pressure binding, overload response, resource report and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the resources child manifest with `workload_classification` present and `resource_report` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
