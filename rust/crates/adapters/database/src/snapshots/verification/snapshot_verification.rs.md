<!-- Snapshot Verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot verification boundary in Database adapter snapshots. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/snapshots/verification/snapshot_verification.rs` at line 1827.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Prove observed contents match selected consistent cut and report explicit absent required evidence.

# Integration

~~~text
Committed source and authorized selection
   ↓
Snapshot Verification
   ↓
Snapshot reader and verification
~~~

# Scalability

No semantic limit is imposed on eligible snapshots records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for snapshot, Book, exact cut, schema, coverage and cursor. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given A paginated snapshot races a concurrent commit in the same Book. Expected: Both pages share one verified cut; a new record is not silently inserted into the scan. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
