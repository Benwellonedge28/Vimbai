<!-- Scope Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the scope validation boundary in Offline Sync push. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/push/validation/scope_validation.rs` at line 1016.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Reject claimed Book outside current authorization before allocating persistent state.

# Integration

~~~text
Device durable queue
   ↓
Scope Validation
   ↓
Receiver intake and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible push records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book and device generation, batch ID, ordered item identity, digest, disposition and receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Power fails after item 1 is stored in a two-item push but before batch response. Expected: Lookup both original IDs. Item 1 returns its durable acceptance; item 2 remains absent or pending according to evidence, not implicitly accepted. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
