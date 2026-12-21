<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability.rs`, `cycle_time.rs`, `downtime.rs`, `first_pass_yield.rs`, `lead_time.rs`, `material_efficiency.rs`, `metric_definition.rs`, `metric_evidence.rs`, `overall_equipment_effectiveness.rs`, `production_volume.rs`, `resource_efficiency.rs`, `schedule_adherence.rs`, `takt_time.rs`, `throughput.rs`, `utilisation.rs`. The pinned owner design declares `src/performance/mod.rs` at line 1827.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `availability.rs`, `changeover.rs`, `cycle_time.rs`, `downtime.rs`, `first_pass_yield.rs`, `lead_time.rs`, `material_efficiency.rs`, `metric_definition.rs`, `metric_evidence.rs`, `overall_equipment_effectiveness.rs`, `production_volume.rs`, `resource_efficiency.rs`, `schedule_adherence.rs`, `takt_time.rs`, `throughput.rs`, `utilisation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `availability.rs`, `cycle_time.rs`, `downtime.rs`, `first_pass_yield.rs`, `lead_time.rs`, `material_efficiency.rs`, `metric_definition.rs`, `metric_evidence.rs`, `overall_equipment_effectiveness.rs`, `production_volume.rs`, `resource_efficiency.rs`, `schedule_adherence.rs`, `takt_time.rs`, `throughput.rs`, `utilisation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved civilian aggregate facts and declared basis
   ↓
Src Performance interface composition
   ↓
authorized reporting projection
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by metric, scope and cutoff. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for qualified version, period, compatible units, aggregate coverage and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Zero versus unknown coverage. Use compatible authorized aggregate totals with one missing observation and one verified zero. Report zero for its observed portion, incomplete coverage for missing, and don't extrapolate or call waste recycled without the separate owner receipt. For this module, compare closure over `availability.rs`, `cycle_time.rs`, `downtime.rs`, `first_pass_yield.rs`, `lead_time.rs`, `material_efficiency.rs`, `metric_definition.rs`, `metric_evidence.rs`, `overall_equipment_effectiveness.rs`, `production_volume.rs`, `resource_efficiency.rs`, `schedule_adherence.rs`, `takt_time.rs`, `throughput.rs`, `utilisation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
