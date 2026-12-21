# Ownership

This file owns the divergent range boundary in Offline Sync anti entropy. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1446 for `rust/crates/platform/offline-sync/src/anti_entropy/discovery/divergent_range.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Pin mismatching positions and proposed lower-level comparison; no destructive replacement.

Reconciliation rule: An observed difference records both source range labels and the observation cut, without treating a differing label as an owner mutation.

# Integration

```text
Pinned inventories for the same scope
   ↓
Offline Sync anti_entropy/divergent_range
   ↓
Repair work and evidence reconciliation
```

# Scalability

No semantic limit is imposed on eligible anti entropy records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for authorized inventory, pinned range, cut, digest version, mismatch and repair proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Two fixture records at cut 9 name distinct labels in range B, while range A agrees; declare only B divergent, with original observation identifiers retained.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-08.

SY90-08 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
