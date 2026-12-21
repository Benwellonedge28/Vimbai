# Ownership

This file owns the isolation level boundary in Database adapter transactions. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../../DATABASE-DESIGN.md) line 1332; design only, not implementation or execution evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Represent requested guarantees explicitly rather than trusting equal vendor level names.

Reconciliation rule: Declared isolation capability must be distinguished from requested isolation, preserving unsupported outcomes.

# Integration

```text
Scoped write and consistency requirements
   ↓
Database adapter transactions/isolation_level
   ↓
Qualified backend and owner reconciliation
```

# Scalability

No semantic limit is imposed on eligible transactions records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Scope, transaction ID, original operation, isolation, participating stores and commitment receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-01` (NotRun), verified [catalogue](../../../DATABASE-DESIGN.md) line 4651.

File-specific proposed acceptance (NotRun): Required serializable with provider descriptor supporting only snapshot; leave serializable unqualified and return unsupported.

DB91-01 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
