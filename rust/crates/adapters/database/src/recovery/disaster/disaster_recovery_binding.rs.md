# Ownership

This file owns the disaster recovery binding boundary in Database adapter recovery. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2385 for `rust/crates/adapters/database/src/recovery/disaster/disaster_recovery_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Prove standard restore, scope checks and authority transitions before starting protected traffic.

Reconciliation rule: Disaster recovery evidence catalogue records original recovery point and separate owner verification/activation references; an attempted restore does not prove service readiness.

# Integration

```text
Pending effects and qualified data lineage
   ↓
Database adapter recovery/disaster_recovery_binding
   ↓
Recovery coordinator and owner evidence
```

# Scalability

No semantic limit is imposed on eligible recovery records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for recovery ID, proof cut, original key, store generation and activation evidence. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): A synthetic candidate record has selected backup reference but no independent verification or activation receipt. Report pending and no active-generation change or traffic.

Case trace: [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) / DB91-08.

DB91-08 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
