# Ownership

This file owns the proposed distributed family facade for Sync Server at `rust/apps/sync-server/src/distributed/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1447`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `instance_identity.rs.md` — master line 1448.
- `deployment_context.rs.md` — master line 1449.
- `shared_state_binding.rs.md` — master line 1450.
- `partition_routing_binding.rs.md` — master line 1451.
- `authority_epoch_binding.rs.md` — master line 1452.
- `fencing_binding.rs.md` — master line 1453.
- `failover_binding.rs.md` — master line 1454.
- `load_distribution_binding.rs.md` — master line 1455.
- `distributed_readiness.rs.md` — master line 1456.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
distributed/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates instance identity, deployment context, shared state binding, partition routing binding, authority epoch binding, fencing binding, failover binding, load distribution binding, distributed readiness and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the distributed child manifest with `instance_identity` present and `distributed_readiness` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
