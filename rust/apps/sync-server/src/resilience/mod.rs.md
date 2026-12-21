# Ownership

This file owns the proposed resilience family facade for Sync Server at `rust/apps/sync-server/src/resilience/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1506`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `dependency_health.rs.md` — master line 1507.
- `degraded_mode.rs.md` — master line 1508.
- `failure_classification.rs.md` — master line 1509.
- `retry_policy_binding.rs.md` — master line 1510.
- `circuit_policy_binding.rs.md` — master line 1511.
- `isolation_binding.rs.md` — master line 1512.
- `pressure_response.rs.md` — master line 1513.
- `resilience_report.rs.md` — master line 1514.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
resilience/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates dependency health, degraded mode, failure classification, retry policy binding, circuit policy binding, isolation binding, pressure response, resilience report and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the resilience child manifest with `dependency_health` present and `resilience_report` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
