# Ownership

This file owns the application acknowledgement boundary in Offline Sync pull. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1063 for `rust/crates/platform/offline-sync/src/pull/acknowledgement/application_acknowledgement.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Require owner-bound proof of applied changes, not a checksum or HTTP response alone.

Reconciliation rule: Application acknowledgement metadata refers to a particular owner-supplied outcome record and does not derive it from receipt count.

# Integration

```text
Committed authorized source cut
   ↓
Offline Sync pull/application_acknowledgement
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

File-specific proposed acceptance (NotRun): Three receipt records are visible, but owner outcome reference exists only for item B; display B as owner outcome observed and the other two as unconfirmed.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-04.

SY90-04 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
