# Ownership

This file owns the replica inventory boundary in Offline Sync replication. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 975 for `rust/crates/platform/offline-sync/src/replication/planning/replica_inventory.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Advertise scoped retained ranges and tombstones as of one immutable cut; never infer missing entries from counts.

Reconciliation rule: A replica-inventory descriptor retains the exact named range, snapshot cut and recorded tombstone reference as discrete data.

# Integration

```text
Authorized scoped inventories
   ↓
Offline Sync replication/replica_inventory
   ↓
Apply worker and replica progress
```

# Scalability

No semantic limit is imposed on eligible replication records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, peer generation, inventory cut, operation ranges, claims and qualified checkpoints. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Fixture inventory X at cut 1 and Y at cut 2 report equal counts but only Y records a tombstone descriptor; report does not claim X and Y equivalent.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-02.

SY90-02 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
