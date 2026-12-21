# Ownership

This file owns the bootstrap request boundary in Offline Sync snapshots. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1584 for `rust/crates/platform/offline-sync/src/snapshots/bootstrap/bootstrap_request.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Identify initial or replacement device lineage, requested projection and authority reference.

Reconciliation rule: A bootstrap request descriptor retains the named snapshot edition and replacement lineage independently from any resulting authority or owner outcome.

# Integration

```text
Verified snapshot and target lineage
   ↓
Offline Sync snapshots/bootstrap_request
   ↓
Isolated staging and activated replica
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

Use versioned records for snapshot identity, source and target generations, manifest, applied cut and pending-operation references. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Mock request for snapshot edition A identifies replacement generation G2, while stored observation references G1; the view records G2 requested and no completed result.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-10.

SY90-10 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
