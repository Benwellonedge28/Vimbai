<!-- Digest Comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns the digest comparison boundary in Offline Sync anti entropy. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/anti_entropy/digests/digest_comparison.rs` at line 1440.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Equal verified digest establishes equivalent selected records only, not domain application or authorization.

# Integration

~~~text
Pinned inventories for the same scope
   ↓
Digest Comparison
   ↓
Repair work and evidence reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible anti entropy records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for authorized inventory, pinned range, cut, digest version, mismatch and repair proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Two inventories have equal counts but differ in one stable identity. Expected: Return a divergent range and require scoped repair. Do not accept complete replica or advance application cursor. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
