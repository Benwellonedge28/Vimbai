<!-- Conflict Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict projection boundary in Offline Sync conflict detection. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/conflict_detection/reporting/conflict_projection.rs` at line 1277.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Mask payload detail and reveal actionable conflict reason only to authorized viewers.

# Integration

~~~text
Authorized contenders and current owner revision
   ↓
Conflict Projection
   ↓
Resolution and operator views
~~~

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

**Proposed; NotRun.** Given An update arrives against a deleted item and a previously approved merge. Expected: Preserve tombstone; report changed base and require new decision rather than recreate. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
