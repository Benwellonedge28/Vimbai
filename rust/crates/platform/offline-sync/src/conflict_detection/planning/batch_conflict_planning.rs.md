# Ownership

This file owns the batch conflict planning boundary in Offline Sync conflict detection. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1270 for `rust/crates/platform/offline-sync/src/conflict_detection/planning/batch_conflict_planning.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Only block dependent work; preserve stable outcomes of unrelated accepted items.

Reconciliation rule: Batch planning metadata distinguishes directly affected entries and entries whose dependency is unresolved, without claiming unrelated items failed.

# Integration

```text
Authorized contenders and current owner revision
   ↓
Offline Sync conflict_detection/batch_conflict_planning
   ↓
Resolution and operator views
```

# Scalability

No semantic limit is imposed on eligible conflict detection records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, resource, base/current revisions, contenders, reason and evidence references. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): A batch inventory contains A and B depending on A, plus independent C; report identifies A conflict, B dependency pending, C unrelated and leaves all owner outcomes unchanged.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-07.

SY90-07 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
