# Ownership

This file owns the deletion conflict boundary in Offline Sync conflict detection. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1265 for `rust/crates/platform/offline-sync/src/conflict_detection/detection/deletion_conflict.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Preserve tombstone generation and do not resurrect with stale disconnected update.

Reconciliation rule: Deletion-conflict reporting retains a historical tombstone reference and the competing revision observation as separate facts.

# Integration

```text
Authorized contenders and current owner revision
   ↓
Offline Sync conflict_detection/deletion_conflict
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

File-specific proposed acceptance (NotRun): A fixture tombstone R6 and late update R3 reference the same item; report preserves both references, labels disagreement, and shows no accepted replacement.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-07.

SY90-07 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
