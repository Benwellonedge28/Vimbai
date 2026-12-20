<!-- Src Cross Border interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cargo_declaration_reference.rs`, `customs_reference.rs`, `immigration_requirement_binding.rs`, `international_journey_reference.rs`, `jurisdiction_binding.rs`, `transit_country_reference.rs`, `transit_document_reference.rs`. The pinned owner design declares `src/cross_border/mod.rs` at line 1899.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `border_crossing.rs`, `border_delay.rs`, `cargo_declaration_reference.rs`, `cross_border_handover.rs`, `customs_reference.rs`, `immigration_requirement_binding.rs`, `international_journey_reference.rs`, `international_permit_reference.rs`, `jurisdiction_binding.rs`, `transit_country_reference.rs`, `transit_document_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `cargo_declaration_reference.rs`, `customs_reference.rs`, `immigration_requirement_binding.rs`, `international_journey_reference.rs`, `jurisdiction_binding.rs`, `transit_country_reference.rs`, `transit_document_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
external authorities and qualified administrative evidence
   ↓
Src Cross Border interface composition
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

**Proposed; NotRun.** Independent administrative evidence. Given a qualified reported border crossing but no permit or receiving authority acceptance for the cargo line, record crossing only. An unrelated authority document and an expired receipt cannot qualify that line. For this module, compare closure over `cargo_declaration_reference.rs`, `customs_reference.rs`, `immigration_requirement_binding.rs`, `international_journey_reference.rs`, `jurisdiction_binding.rs`, `transit_country_reference.rs`, `transit_document_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
