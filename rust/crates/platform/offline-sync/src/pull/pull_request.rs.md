# Ownership

This file owns the pull request boundary in Offline Sync pull. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../OFFLINE-SYNC-DESIGN.md) line 1040 for `rust/crates/platform/offline-sync/src/pull/pull_request.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Identify authorized checkpoint and requested view; absence of a cursor starts bootstrap, not a guessed full-resync.

Reconciliation rule: An administrative request descriptor retains its selection edition and original requested interval independently of the returned record count.

# Integration

```text
Committed authorized source cut
   ↓
Offline Sync pull/pull_request
   ↓
Receiver staging and receipts
```

# Scalability

No semantic limit is imposed on eligible pull records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for receiver scope, stream partition, cut, filter version, cursor and acknowledgement grade. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): A stored request descriptor specifies positions 11 through 15; the linked response lists two observations, and the request metadata still shows 11 through 15.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) / SY90-04.

SY90-04 (NotRun) in the [owning master](../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
