<!-- Src Environmental Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `certification_reference.rs`, `lifecycle_assessment_reference.rs`, `packaging_evidence.rs`, `purchased_emissions_input.rs`, `purchased_resource_evidence.rs`, `reconciliation.rs`, `recycled_content_reference.rs`, `resource_origin_evidence.rs`, `supplier_environmental_reference.rs`. The pinned owner design declares `src/environmental_integration/mod.rs` at line 1969.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `certification_reference.rs`, `lifecycle_assessment_reference.rs`, `packaging_evidence.rs`, `purchased_emissions_input.rs`, `purchased_resource_evidence.rs`, `reconciliation.rs`, `recycled_content_reference.rs`, `resource_origin_evidence.rs`, `supplier_environmental_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `certification_reference.rs`, `lifecycle_assessment_reference.rs`, `packaging_evidence.rs`, `purchased_emissions_input.rs`, `purchased_resource_evidence.rs`, `reconciliation.rs`, `recycled_content_reference.rs`, `resource_origin_evidence.rs`, `supplier_environmental_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified resource facts and Environmental outcomes
   ↓
Src Environmental Integration interface composition
   ↓
authorized environmental evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by purchase source and verified owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for resource quantities, origin/packaging refs and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent tax and evidence scope. Receive qualifying source invoice but missing tax decision and unqualified recycled-content statement. Keep tax and environmental dispositions unknown. Verify a document digest but wrong supplier scope; deny binding despite byte integrity and do not expose unrelated documents. For this module, compare closure over `certification_reference.rs`, `lifecycle_assessment_reference.rs`, `packaging_evidence.rs`, `purchased_emissions_input.rs`, `purchased_resource_evidence.rs`, `reconciliation.rs`, `recycled_content_reference.rs`, `resource_origin_evidence.rs`, `supplier_environmental_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
