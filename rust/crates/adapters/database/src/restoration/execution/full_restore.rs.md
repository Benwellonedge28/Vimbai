# Ownership

This file owns the full restore boundary in Database adapter restoration. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2326 for `rust/crates/adapters/database/src/restoration/execution/full_restore.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Accept full only after required identities, relationships and durable cut are verified.

Reconciliation rule: A full-restore outcome record stores declared extent, required identity and relationship coverage independently of external verification; equal row counts alone cannot establish restoration.

# Integration

```text
Verified archive and current authority
   ↓
Database adapter restoration/full_restore
   ↓
Staged restore and active store pointer
```

# Scalability

No semantic limit is imposed on eligible restoration records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for restore plan, archive and source cut, staged generation, coverage and activation receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Two inert restore reports declare 10 rows but one lacks one relationship reference. Preserve incomplete status and no generation activation.

Case trace: [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) / DB91-07.

DB91-07 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
