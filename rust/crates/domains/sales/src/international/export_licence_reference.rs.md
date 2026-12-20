<!-- Export Licence Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns export licence reference for Sales `international`. The pinned owner design declares `src/international/export_licence_reference.rs` at line 1553.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Record competent licence scope, validity and proof; never auto-issue or bypass. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified border, taxation and commercial evidence owners
   ↓
Export Licence Reference evidence boundary
   ↓
restricted international order readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by jurisdiction scope and authority effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for jurisdiction/version, qualified refs, exact currencies and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Intercompany and nonmonetary scope.** Create separate reciprocal sale and purchase evidence of the same nominal amount but in incompatible currencies; reconcile no payable or settlement until qualified matching exists. Represent USD cash and measured commodity consideration separately; a valuation alone proves neither transfer nor recognition. At the export licence reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Record competent licence scope, validity and proof; never auto-issue or bypass. Compare the independent source result, not an inferred write.
