<!-- Coverage Manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the coverage manifest boundary in Offline Sync partial replication. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/partial_replication/coverage_manifest.rs` at line 1559.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Account for each expected component by identity and cut; equal row totals do not prove completeness.

# Integration

~~~text
Authorized selection and expected components
   ↓
Coverage Manifest
   ↓
Read projections and eligibility gate
~~~

# Scalability

No semantic limit is imposed on eligible partial replication records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for projection, expected/included components, excluded ranges, cut and completeness state. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given A selective replica is missing a mandatory permission-bound document. Expected: Show incomplete and block dependent work without revealing restricted fields; independent covered work proceeds. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
