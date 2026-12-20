<!-- International Permit Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns international permit reference for Transport `cross_border`. The pinned owner design declares `src/cross_border/international_permit_reference.rs` at line 1905.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Resolve externally issued permit with condition and time scope; a submission is not a permit. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
external authorities and qualified administrative evidence
   ↓
International Permit Reference evidence boundary
   ↓
scoped civilian journey and handoff readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, authority namespace and effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg, authority/document reference, validity, scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Independent administrative evidence.** Given a qualified reported border crossing but no permit or receiving authority acceptance for the cargo line, record crossing only. An unrelated authority document and an expired receipt cannot qualify that line. At the international permit reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Resolve externally issued permit with condition and time scope; a submission is not a permit. Compare the independent source result, not an inferred write.
