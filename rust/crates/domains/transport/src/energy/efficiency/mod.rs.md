<!-- Src Energy Efficiency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consumption_baseline.rs`, `consumption_deviation.rs`, `distance_per_unit.rs`, `energy_per_distance.rs`. The pinned owner design declares `src/energy/efficiency/mod.rs` at line 1602.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `consumption_baseline.rs`, `consumption_deviation.rs`, `distance_per_unit.rs`, `energy_per_distance.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `consumption_baseline.rs`, `consumption_deviation.rs`, `distance_per_unit.rs`, `energy_per_distance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified meter, purchase and stock issue evidence
   ↓
Src Energy Efficiency interface composition
   ↓
fleet cost/resource readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by session, observed sequence and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle/session, measurement basis, unit, source revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Consumption versus purchase. For 100 km accepted distance and 8 L metered consumption, with 10 L purchased, the qualified consumption metric is 8 L/100 km, not 10. Unknown distance gives unknown metric; known zero denominator is NotApplicable. Financial/payment outcome remains independent. For this module, compare closure over `consumption_baseline.rs`, `consumption_deviation.rs`, `distance_per_unit.rs`, `energy_per_distance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
