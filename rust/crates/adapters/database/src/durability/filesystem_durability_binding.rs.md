# Ownership

This file owns the filesystem durability binding boundary in Database adapter durability. Planned in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2227; design only, not implementation or execution evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

For file replacement require verified supported filesystem persistence semantics before calling it durable.

Reconciliation rule: Store only provider-supplied qualified durable-cut observation, distinct from a response payload or locally staged revision.

# Integration

```text
Storage commit and persistence evidence
   ↓
Database adapter durability/filesystem_durability_binding
   ↓
Domain outcome qualification
```

# Scalability

No semantic limit is imposed on eligible durability records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for durability profile, backing store, barrier proof, transaction and source position. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-06` (NotRun), verified [catalogue](../../DATABASE-DESIGN.md) line 4656.

File-specific proposed acceptance (NotRun): Staged cut C8 and independently qualified stored cut C7 yield C7 confirmed and C8 uncertain, never inference from successful payload alone.

DB91-06 (NotRun) in the [owning master](../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
