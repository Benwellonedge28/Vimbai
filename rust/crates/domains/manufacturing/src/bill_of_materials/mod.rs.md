<!-- Src Bill Of Materials interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `comparison.rs`, `component.rs`, `definition.rs`, `effectivity.rs`, `revision.rs`, `validation.rs`. The pinned owner design declares `src/bill_of_materials/mod.rs` at line 582.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `alternatives`, `approval.rs`, `comparison.rs`, `component.rs`, `definition.rs`, `effectivity.rs`, `explosion`, `hierarchy`, `implosion`, `quantity.rs`, `revision.rs`, `types`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `comparison.rs`, `component.rs`, `definition.rs`, `effectivity.rs`, `revision.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved ordinary component metadata owners
   ↓
Src Bill Of Materials interface composition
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

**Proposed; NotRun.** BOM and lineage. A normal civilian product planning BOM V1 refers to authorized component A; V2 substitutes qualified B. Existing work pinned to V1 retains A and scanned lot evidence, no inferred B. Any missing/cyclic component or Book mismatch blocks the new plan mapping. For this module, compare closure over `comparison.rs`, `component.rs`, `definition.rs`, `effectivity.rs`, `revision.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
