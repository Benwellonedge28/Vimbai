<!-- Operation Provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns the operation provenance boundary in Offline Sync operations. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/operations/operation_provenance.rs` at line 813.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Retain original author, recorded device generation and current validator separately; restoring a replica does not change authorship.

# Integration

~~~text
Captured Book intent
   ↓
Operation Provenance
   ↓
Domain application port
~~~

# Scalability

No semantic limit is imposed on eligible operations records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book, device generation, original operation, predecessor, digest, status and owner receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Apply an original Book operation, then retry it with matching and changed payloads. Expected: Matching ID and digest returns the original receipt; changed digest is rejected. No second effect is committed. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
