# Ownership

This file owns the corruption recovery boundary in Database adapter recovery. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2374 for `rust/crates/adapters/database/src/recovery/corruption/corruption_recovery.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Recover from qualified copy without writing over last known good before validation.

Reconciliation rule: Recovery report metadata associates candidate and previous known-good generation separately; a declared recovery attempt is not verified restoration.

# Integration

```text
Pending effects and qualified data lineage
   ↓
Database adapter recovery/corruption_recovery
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

File-specific proposed acceptance (NotRun): A synthetic summary identifies candidate C and original G, but candidate verification missing. Keep G as last qualified reference, C pending; no copying or restoration.

Case trace: [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) / DB91-08.

DB91-08 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
