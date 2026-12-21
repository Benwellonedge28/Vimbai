# Ownership

This file owns the proposed recovery family facade for Sync Server at `rust/apps/sync-server/src/recovery/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1525`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `startup_recovery.rs.md` — master line 1526.
- `interrupted_connection.rs.md` — master line 1527.
- `interrupted_stream.rs.md` — master line 1528.
- `uncertain_acknowledgement.rs.md` — master line 1529.
- `checkpoint_recovery_binding.rs.md` — master line 1530.
- `dependency_recovery.rs.md` — master line 1531.
- `authority_recovery_binding.rs.md` — master line 1532.
- `recovery_report.rs.md` — master line 1533.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
recovery/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates startup recovery, interrupted connection, interrupted stream, uncertain acknowledgement, checkpoint recovery binding, dependency recovery, authority recovery binding, recovery report and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the recovery child manifest with `startup_recovery` present and `recovery_report` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
