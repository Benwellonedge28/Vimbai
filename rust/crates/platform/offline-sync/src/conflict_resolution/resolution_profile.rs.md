# Ownership

This file owns the resolution profile boundary in Offline Sync conflict resolution. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../OFFLINE-SYNC-DESIGN.md) line 1289 for `rust/crates/platform/offline-sync/src/conflict_resolution/resolution_profile.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Define Book/resource limits and approved authority; cannot inherit a broader profile on fallback.

Reconciliation rule: A descriptive profile record carries its specific Book/resource scope and edition, not effective permissions or approval.

# Integration

```text
Classified conflict and fresh authority
   ↓
Offline Sync conflict_resolution/resolution_profile
   ↓
Resource owner and evidence journal
```

# Scalability

No semantic limit is imposed on eligible conflict resolution records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for conflict reference, strategy and policy revision, contender digests, actor authority and resulting receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): Two profile catalogue entries share label Standard but declare distinct resource classes; listing shows distinct scope and edition, without emitting an authorization decision.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) / SY90-07.

SY90-07 (NotRun) in the [owning master](../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
