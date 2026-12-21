<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cargo_load_factor.rs`, `delivery_success_rate.rs`, `empty_running_distance.rs`, `fleet_utilisation.rs`, `freight_distance.rs`, `fuel_efficiency.rs`, `maintenance_downtime.rs`, `metric_definition.rs`, `on_time_arrival.rs`, `on_time_departure.rs`, `operational_snapshot.rs`, `passenger_distance.rs`, `passenger_load_factor.rs`, `trip_completion_rate.rs`, `vehicle_availability.rs`. The pinned owner design declares `src/performance/mod.rs` at line 2260.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `cargo_load_factor.rs`, `delivery_success_rate.rs`, `empty_running_distance.rs`, `fleet_utilisation.rs`, `freight_distance.rs`, `fuel_efficiency.rs`, `maintenance_downtime.rs`, `metric_definition.rs`, `on_time_arrival.rs`, `on_time_departure.rs`, `operational_snapshot.rs`, `passenger_distance.rs`, `passenger_load_factor.rs`, `trip_completion_rate.rs`, `vehicle_availability.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `cargo_load_factor.rs`, `delivery_success_rate.rs`, `empty_running_distance.rs`, `fleet_utilisation.rs`, `freight_distance.rs`, `fuel_efficiency.rs`, `maintenance_downtime.rs`, `metric_definition.rs`, `on_time_arrival.rs`, `on_time_departure.rs`, `operational_snapshot.rs`, `passenger_distance.rs`, `passenger_load_factor.rs`, `trip_completion_rate.rs`, `vehicle_availability.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Transport evidence and measurement definitions
   ↓
Src Performance interface composition
   ↓
authorized reporting and operations readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by period, metric edition and verified evidence IDs. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for metric edition, numerator/denominator basis, period and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Denominator and incomplete coverage. Out of ten eligible trips, eight have final outcomes, five of those completed, and two are unknown. Report five confirmed completed, eight observed, ten eligible; do not treat missing outcomes as failed or report 5/8 as the final population completion rate. Retain exact units and pinned method. For this module, compare closure over `cargo_load_factor.rs`, `delivery_success_rate.rs`, `empty_running_distance.rs`, `fleet_utilisation.rs`, `freight_distance.rs`, `fuel_efficiency.rs`, `maintenance_downtime.rs`, `metric_definition.rs`, `on_time_arrival.rs`, `on_time_departure.rs`, `operational_snapshot.rs`, `passenger_distance.rs`, `passenger_load_factor.rs`, `trip_completion_rate.rs`, `vehicle_availability.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
