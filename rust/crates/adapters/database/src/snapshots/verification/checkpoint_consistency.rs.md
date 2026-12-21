# Ownership

This file owns the checkpoint consistency boundary in Database adapter snapshots. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1826; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Reject mixed-era component cuts unless a qualified lineage reconciles them.

Reconciliation rule: Checkpoint consistency observation records source edition and actual observed checkpoint, not presumed latest state.

# Integration

```text
Committed source and authorized selection
   ↓
Database adapter snapshots/checkpoint_consistency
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

Historical named case `DB91-04` (NotRun), exact verified owner master line 4654; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic source cut C3 and observed checkpoint C2 with same count; display mismatch and incomplete verification.

DB91-04 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
