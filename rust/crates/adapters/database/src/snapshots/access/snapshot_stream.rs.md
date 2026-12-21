# Ownership

This file owns the snapshot stream boundary in Database adapter snapshots. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../../DATABASE-DESIGN.md) line 1820; design only, not implementation or execution evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Reserve decoded buffers, apply backpressure and retain resumable cursor.

Reconciliation rule: Streaming snapshot descriptors retain captured cut and order, independently of stream completion.

# Integration

```text
Committed source and authorized selection
   ↓
Database adapter snapshots/snapshot_stream
   ↓
Snapshot reader and verification
```

# Scalability

No semantic limit is imposed on eligible snapshots records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for snapshot, Book, exact cut, schema, coverage and cursor. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-04` (NotRun), verified [catalogue](../../../DATABASE-DESIGN.md) line 4654.

File-specific proposed acceptance (NotRun): Page 1 of snapshot S3 cut C5 is observed but the second page is missing; report incomplete stream at C5, not a complete S3.

DB91-04 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
