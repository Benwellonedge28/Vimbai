<!-- Causal Comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns the causal comparison boundary in Offline Sync causality. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/causality/comparison/causal_comparison.rs` at line 1170.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Produce reproducible relation for same inputs, retain uncertainty when compaction removed required evidence.

# Integration

~~~text
Trusted origin and predecessor references
   ↓
Causal Comparison
   ↓
Conflict planner and replication scheduler
~~~

# Scalability

No semantic limit is imposed on eligible causality records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for replica ID and epoch, dependency IDs, clock components, frontier and compacted provenance. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Two devices edit the same base using equal wall times and disconnected causal histories. Expected: Classify concurrent or unknown according to evidence. No timestamp winner or duplicate posting. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
