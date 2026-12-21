<!-- Src Assets Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_evidence.rs`, `asset_adjustment_reference.rs`, `asset_candidate.rs`, `asset_registration_confirmation.rs`, `asset_registration_request.rs`, `commissioning_reference.rs`, `construction_in_progress_reference.rs`, `cost_component_evidence.rs`, `reconciliation.rs`. The pinned owner design declares `src/assets_integration/mod.rs` at line 1690.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acquisition_evidence.rs`, `asset_adjustment_reference.rs`, `asset_candidate.rs`, `asset_registration_confirmation.rs`, `asset_registration_request.rs`, `commissioning_reference.rs`, `construction_in_progress_reference.rs`, `cost_component_evidence.rs`, `reconciliation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acquisition_evidence.rs`, `asset_adjustment_reference.rs`, `asset_candidate.rs`, `asset_registration_confirmation.rs`, `asset_registration_request.rs`, `commissioning_reference.rs`, `construction_in_progress_reference.rs`, `cost_component_evidence.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified acquisition and independently issued Assets records
   ↓
Src Assets Integration interface composition
   ↓
registration and cost evidence ports
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by asset request and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for asset and purchase IDs, accepted evidence and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Asset and digital classification. Goods arrival and received supplier document interact with physical asset registration or digital access issuance. Qualified register entry does not prove commissioning or capitalization; login/invoice does not prove licence grant. Require competent authorization, original purchase scope and correct evidence edition. For this module, compare closure over `acquisition_evidence.rs`, `asset_adjustment_reference.rs`, `asset_candidate.rs`, `asset_registration_confirmation.rs`, `asset_registration_request.rs`, `commissioning_reference.rs`, `construction_in_progress_reference.rs`, `cost_component_evidence.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
