<!-- Replication Result; planned design only, no implementation claimed. -->

# Ownership

This file owns the replication result boundary in Offline Sync replication. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/replication/replication_result.rs` at line 970.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Report compared, durably accepted, applied, deferred and missing separately, with cursor lineage.

# Integration

~~~text
Authorized scoped inventories
   ↓
Replication Result
   ↓
Apply worker and replica progress
~~~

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

**Proposed; NotRun.** Given Replica B lacks range 4–6 and has observed range 7–8. Expected: Fetch permitted dependencies and missing intervals. Prefix remains at 3 until 4–6 are qualified; 7–8 do not reset the cut. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
