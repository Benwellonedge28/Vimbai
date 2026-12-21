<!-- Src Tracking composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `congestion_observation.rs`, `geofence_binding.rs`, `journey_position.rs`, `location_freshness.rs`, `observation_freshness.rs`, `provider_binding.rs`, `route_availability.rs`, `shipment_position.rs`, `tracking_history.rs`, `tracking_reference.rs`, `tracking_session.rs`, `tracking_verification.rs`, `traffic_observation.rs`, `travel_time_observation.rs`, `vehicle_position.rs`. The pinned owner design declares `src/tracking/mod.rs` at line 1790.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `congestion_observation.rs`, `estimated_arrival.rs`, `geofence_binding.rs`, `journey_position.rs`, `location_freshness.rs`, `observation_freshness.rs`, `provider_binding.rs`, `route_availability.rs`, `shipment_position.rs`, `tracking_history.rs`, `tracking_reference.rs`, `tracking_session.rs`, `tracking_verification.rs`, `tracking_visibility.rs`, `traffic_observation.rs`, `travel_time_observation.rs`, `vehicle_position.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `congestion_observation.rs`, `geofence_binding.rs`, `journey_position.rs`, `location_freshness.rs`, `observation_freshness.rs`, `provider_binding.rs`, `route_availability.rs`, `shipment_position.rs`, `tracking_history.rs`, `tracking_reference.rs`, `tracking_session.rs`, `tracking_verification.rs`, `traffic_observation.rs`, `travel_time_observation.rs`, `vehicle_position.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
authorized civilian observation providers
   ↓
Src Tracking composition contract
   ↓
purpose-limited tracker and event readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource, source epoch and accepted sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque resource ID, observed/received time, authorized position granularity and evidence quality. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Scope and delayed readings.** Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal. Independently exercise the boundary with `congestion_observation.rs`, `geofence_binding.rs`, `journey_position.rs`, `location_freshness.rs`, `observation_freshness.rs`, `provider_binding.rs`, `route_availability.rs`, `shipment_position.rs`, `tracking_history.rs`, `tracking_reference.rs`, `tracking_session.rs`, `tracking_verification.rs`, `traffic_observation.rs`, `travel_time_observation.rs`, `vehicle_position.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
