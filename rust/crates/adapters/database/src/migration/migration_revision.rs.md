<!-- Migration Revision; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration revision boundary in Database adapter migration. Planned in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/migration/migration_revision.rs` at line 1863.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Compare expected predecessor before applying new revision; no skip by numeric sorting.

# Integration

~~~text
Versioned schema plan and pinned cut
   ↓
Migration Revision
   ↓
Compatible readers and activation gate
~~~

# Scalability

No semantic limit is imposed on eligible migration records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for migration ID, old/new revision, source cut, mapping, chunk progress and verification receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Migration has equal record counts but links a payment to a different stable customer ID. Expected: Block activation, preserve original view and report relationship mismatch. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
