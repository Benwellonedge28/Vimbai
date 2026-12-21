# Ownership

This file owns the dependency selection boundary in Offline Sync push. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1012 for `rust/crates/platform/offline-sync/src/push/preparation/dependency_selection.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Include required authorized predecessors or mark blocked; never fill gaps with synthetic foreign objects.

Reconciliation rule: A preparation report records required predecessor references and missing evidence distinct from selected item identities.

# Integration

```text
Device durable queue
   ↓
Offline Sync push/dependency_selection
   ↓
Receiver intake and reconciliation
```

# Scalability

No semantic limit is imposed on eligible push records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book and device generation, batch ID, ordered item identity, digest, disposition and receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Synthetic item B identifies predecessor A, while A appears in a separate missing-evidence list; report preserves B pending and A unobserved without inventing a substitute predecessor.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-03.

SY90-03 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
