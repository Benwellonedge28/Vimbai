<!-- Authorised Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised projection boundary in Offline Sync pull. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/pull/selection/authorised_projection.rs` at line 1050.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Provide only authorized columns and explicitly mark coverage as limited when dependencies cannot be disclosed.

# Integration

~~~text
Committed authorized source cut
   ↓
Authorised Projection
   ↓
Receiver staging and receipts
~~~

# Scalability

No semantic limit is imposed on eligible pull records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for receiver scope, stream partition, cut, filter version, cursor and acknowledgement grade. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given A receiver downloads one page, loses power, and resumes with a changed selection. Expected: Reject old cursor for changed selection, retain verified original position and require a new scoped baseline. No hidden skipped rows. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
