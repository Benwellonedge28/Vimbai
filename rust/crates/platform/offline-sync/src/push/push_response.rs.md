# Ownership

This file owns the push response boundary in Offline Sync push. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../OFFLINE-SYNC-DESIGN.md) line 1004 for `rust/crates/platform/offline-sync/src/push/push_response.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Report per-item grades and pending outcomes separately from transport success and stable counts.

Reconciliation rule: Response metadata can report incomplete per-item observations without claiming the batch has a single common final outcome.

# Integration

```text
Device durable queue
   ↓
Offline Sync push/push_response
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

File-specific proposed acceptance (NotRun): Request has X, Y, Z and response describes X as observed accepted and Z as unresolved; Y is unobserved, and whole-batch outcome remains incomplete.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) / SY90-03.

SY90-03 (NotRun) in the [owning master](../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
