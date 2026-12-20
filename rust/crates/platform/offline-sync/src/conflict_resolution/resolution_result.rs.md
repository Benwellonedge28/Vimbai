<!-- Resolution Result; planned design only, no implementation claimed. -->

# Ownership

This file owns the resolution result boundary in Offline Sync conflict resolution. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/conflict_resolution/resolution_result.rs` at line 1291.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Expose deferred, refused, applied and unknown distinctly, with matched owner evidence.

# Integration

~~~text
Classified conflict and fresh authority
   ↓
Resolution Result
   ↓
Resource owner and evidence journal
~~~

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

**Proposed; NotRun.** Given An update arrives against a deleted item and a previously approved merge. Expected: Preserve tombstone; report changed base and require new decision rather than recreate. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
