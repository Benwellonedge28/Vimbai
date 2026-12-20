<!-- Integration assets interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped integration assets public surface, including asset_usage_observation.rs, depreciation_input.rs, fixed_asset_reference.rs, impairment_indicator.rs, leased_asset_reference.rs, vehicle_asset_mapping.rs. The pinned owner design declares `src/integration/assets/mod.rs` at line 2059.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `asset_usage_observation.rs`, `depreciation_input.rs`, `fixed_asset_reference.rs`, `impairment_indicator.rs`, `leased_asset_reference.rs`, `vehicle_asset_mapping.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved domain sources and Transport events
   ↓
Integration assets interface boundary
   ↓
qualified domain ports
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped operation and immutable owner result. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, request ID, typed reference and receipt kind/edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial cross-operator result. Release offer for eight cargo units: remote carrier accepts six, rejects one and provides no outcome for one. Preserve prior current custody for the two unaccepted units. Do not treat an integration acknowledgment or commercial settlement status as custody authority. For integration assets, use the following isolated fixture assertion: Import the named documented public surface for asset_usage_observation.rs, depreciation_input.rs, fixed_asset_reference.rs, impairment_indicator.rs, leased_asset_reference.rs, vehicle_asset_mapping.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
