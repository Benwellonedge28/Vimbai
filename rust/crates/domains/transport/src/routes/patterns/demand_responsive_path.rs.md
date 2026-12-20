<!-- Demand responsive path; planned design only, no implementation claimed. -->

# Ownership

This file owns demand responsive path for Transport `routes/patterns`. The pinned owner design declares `src/routes/patterns/demand_responsive_path.rs` at line 790.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind route plan to accepted demand and approved envelope; do not promote unmet request to confirmed stop. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved civilian routing planner
   ↓
Demand responsive path
   ↓
timetable and historical trip reader
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by route edition and segment occurrence sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for route revision, occurrence ID/order, validity and direction. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Route and topology revisions. Use circular A→B→A with distinct A occurrence IDs, only directed edges and an approved initial route. Publish a new revision without B. An existing trip still refers to its original ordered stops; a planning query cannot manufacture reverse links or treat missing distance as zero. For demand responsive path, use the following isolated fixture assertion: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.
