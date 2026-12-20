<!-- Compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns compatibility for Manufacturing `bill_of_materials/alternatives`. Planned Rust target: `src/bill_of_materials/alternatives/compatibility.rs`. This is a design contract, not an existing callable interface. The pinned owner design declares `src/bill_of_materials/alternatives/compatibility.rs` at line 608.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Record independently approved product/component compatibility for civilian parts only, not how to fabricate or substitute. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
approved ordinary component metadata owners
   ↓
Compatibility
   ↓
inventory and administrative planning
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by product edition and component occurrence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for civil product edition, scoped component ref, exact amount/unit and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** BOM and lineage. A normal civilian product planning BOM V1 refers to authorized component A; V2 substitutes qualified B. Existing work pinned to V1 retains A and scanned lot evidence, no inferred B. Any missing/cyclic component or Book mismatch blocks the new plan mapping. For the compatibility boundary, assert the named invariant without changing owner state; record missing coverage separately.
