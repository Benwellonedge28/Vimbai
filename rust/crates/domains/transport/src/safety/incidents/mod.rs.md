<!-- Src Safety Incidents interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accident_record.rs`, `breakdown_record.rs`, `incident_evidence.rs`, `incident_record.rs`, `injury_reference.rs`. The pinned owner design declares `src/safety/incidents/mod.rs` at line 1706.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `accident_record.rs`, `breakdown_record.rs`, `incident_evidence.rs`, `incident_record.rs`, `injury_reference.rs`, `near_miss.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `accident_record.rs`, `breakdown_record.rs`, `incident_evidence.rs`, `incident_record.rs`, `injury_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
competent civilian restriction and incident authorities
   ↓
Src Safety Incidents interface composition
   ↓
qualified administrative readiness readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by event identity, effective time and qualified outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for incident or restriction ID, affected resource, scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Maintenance complete but not released. Vehicle configuration V2 has a hold and work-complete record. V1 inspection and a V2 work receipt are insufficient to clear it. Independently qualified V2 release with correct restriction link removes only that hold. A separate open restriction keeps operational readiness false. For this module, compare closure over `accident_record.rs`, `breakdown_record.rs`, `incident_evidence.rs`, `incident_record.rs`, `injury_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
