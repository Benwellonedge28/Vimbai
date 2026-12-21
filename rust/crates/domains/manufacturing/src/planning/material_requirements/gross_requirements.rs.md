<!-- Gross Requirements evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns gross requirements for Manufacturing `planning/material_requirements`. The pinned owner design declares `src/planning/material_requirements/gross_requirements.rs` at line 856.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Calculate ordinary product inventory demand from qualified approved BOM and quantities using typed units; no recipes or fabrication procedures. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
approved capacity, ordinary goods demand and independent restrictions
   ↓
Gross Requirements evidence boundary
   ↓
ordinary scheduling and plan publication
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by plan edition, bucket and stable candidate order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for horizon and as-of, plan revision, constraints and feasibility. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Capacity and schedule.** Two ordinary work requests compete for one approved resource in [08:00,09:00). Only one qualifies for committed reservation; adjacent [09:00,10:00) need not conflict. Stale/unavailable authority leaves candidate unresolved; publishing a schedule does not control equipment. At the gross requirements boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare source result, not an inferred write.
