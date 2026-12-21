<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `capacity.rs`, `cargo_location.rs`, `carrier_performance.rs`, `consignments.rs`, `custody_history.rs`, `delivery_status.rs`, `distribution.rs`, `exceptions.rs`, `logistics_orders.rs`, `pagination.rs`, `reconciliation.rs`, `returns.rs`, `shipment_history.rs`, `shipment_status.rs`, `shipments.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2517.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. Expose the mapped child interfaces: `capacity.rs`, `cargo_location.rs`, `carrier_performance.rs`, `consignments.rs`, `custody_history.rs`, `delivery_status.rs`, `distribution.rs`, `exceptions.rs`, `logistics_orders.rs`, `pagination.rs`, `reconciliation.rs`, `returns.rs`, `shipment_history.rs`, `shipment_status.rs`, `shipments.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `capacity.rs`, `cargo_location.rs`, `carrier_performance.rs`, `consignments.rs`, `custody_history.rs`, `delivery_status.rs`, `distribution.rs`, `exceptions.rs`, `logistics_orders.rs`, `pagination.rs`, `reconciliation.rs`, `returns.rs`, `shipment_history.rs`, `shipment_status.rs`, `shipments.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Src Queries module boundary
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. In a synthetic composition fixture, import each previously qualified child (`capacity.rs`, `cargo_location.rs`, `carrier_performance.rs`, `consignments.rs`, `custody_history.rs`, `delivery_status.rs`, `distribution.rs`, `exceptions.rs`, `logistics_orders.rs`, `pagination.rs`, `reconciliation.rs`, `returns.rs`, `shipment_history.rs`, `shipment_status.rs`, `shipments.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
