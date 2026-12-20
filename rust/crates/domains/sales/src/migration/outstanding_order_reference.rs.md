<!-- Sales outstanding order reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns outstanding order reference for Sales `migration`. Planned Rust target: `src/migration/outstanding_order_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Carry verified outstanding portion as-of, excluding duplicates/releases and preserving disputed quantities

# Integration

~~~text
authorized source snapshot and mapping approvals
   ↓
Sales outstanding order reference contract
   ↓
staged validation, cutover and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by source stable ID and checkpoint provenance. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for source record, target mapping, checkpoint, original edition and qualification. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Import relationship collision. Migrate equal aggregate row counts and amounts but swapped original customer/order linkage. Prevent cutover, keep old reads live, preserve original terms/issued invoices and publish only after verified injective mappings and tested rollback. Check the outstanding order reference boundary against the named owner proof.
