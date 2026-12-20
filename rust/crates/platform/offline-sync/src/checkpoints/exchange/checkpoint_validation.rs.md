<!-- Checkpoint Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint validation boundary in Offline Sync checkpoints. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/checkpoints/exchange/checkpoint_validation.rs` at line 1093.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Reject unknown proof type or mismatched selection/version, and check previous position.

# Integration

~~~text
Qualified contiguous positions
   ↓
Checkpoint Validation
   ↓
Resume planner and replica store
~~~

# Scalability

No semantic limit is imposed on eligible checkpoints records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, generation, projection, position, grade, expected revision and coverage proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given A worker offers applied position 8 while a required receipt at 7 is missing. Expected: Applied remains at 6; received can be 8. A competing stale checkpoint revision cannot advance either counter. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
