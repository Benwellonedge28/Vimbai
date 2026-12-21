# Ownership

This file owns the proposed federation binding family facade for Sync Server at `rust/apps/sync-server/src/federation_binding/mod.rs`, declared by `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1427`. It aggregates the declared child reference contracts, not their implementations or owner state.

# Does not own

This file does not own the independent owner mechanisms of its child modules, financial authority, live hosting or execution, data persistence, or active policy.

# Invariants

The facade exposes exactly the following named child design contracts, each with distinct evidence roles; all are present in this design set.

- `peer_context.rs.md` — master line 1428.
- `installation_identity.rs.md` — master line 1429.
- `trust_binding.rs.md` — master line 1430.
- `capability_negotiation.rs.md` — master line 1431.
- `authority_binding.rs.md` — master line 1432.
- `exchange_binding.rs.md` — master line 1433.
- `revocation_binding.rs.md` — master line 1434.
- `reconciliation_binding.rs.md` — master line 1435.
- `federation_evidence.rs.md` — master line 1436.

An omitted child cannot be manufactured by another child's success. The facade records incompleteness rather than upgrading it to readiness.

# Integration

```text
Owner-supplied synthetic reference observations
    ↓
federation_binding/mod.rs (documentary facade)
    ↓
Sync Server root design consumer
```

The aggregate separates peer context, installation identity, trust binding, capability negotiation, authority binding, exchange binding, revocation binding, reconciliation binding, federation evidence and keeps child scope and provenance apparent.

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

Proposed synthetic case (NotRun): provide the federation binding child manifest with `peer_context` present and `federation_evidence` absent. Assert an incomplete facade report identifies that exact absent contract. Supply all declared child references and assert documentary closure only, never execution readiness.
