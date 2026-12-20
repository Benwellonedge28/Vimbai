<!-- Optimisation Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns optimisation binding for Transport `dispatch/optimisation`. The pinned owner design declares `src/dispatch/optimisation/optimisation_binding.rs` at line 1012.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Treat solver output as recommendation against frozen inputs; revalidate before applying. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved demand and qualified resource availability
   ↓
Optimisation Binding evidence boundary
   ↓
trip assignment reader and operations staff
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by dated service occurrence, operation and result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for dispatch action, expected revision, resource ID, owner and result status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Dispatch and concurrent assignment.** Race two authorized dispatch requests on one exclusive vehicle and driver at overlapping times. Only one can commit; the loser retains conflict evidence. A stale restarted writer cannot commit after its epoch is fenced; a manual dispatch must not bypass the same rules. At the optimisation binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare the independent source result, not an inferred write.
