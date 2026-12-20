<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `carrier_status.rs`, `cold_chain_status.rs`, `delivery_status.rs`, `distribution_status.rs`, `exception_status.rs`, `logistics_dashboard.rs`, `logistics_metrics.rs`, `network_status.rs`, `rebuild.rs`, `reconciliation_status.rs`, `shipment_overview.rs`. The pinned owner design declares `src/projections/mod.rs` at line 2543.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. Expose the mapped child interfaces: `carrier_status.rs`, `cold_chain_status.rs`, `delivery_status.rs`, `distribution_status.rs`, `exception_status.rs`, `logistics_dashboard.rs`, `logistics_metrics.rs`, `network_status.rs`, `rebuild.rs`, `reconciliation_status.rs`, `shipment_overview.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `carrier_status.rs`, `cold_chain_status.rs`, `delivery_status.rs`, `distribution_status.rs`, `exception_status.rs`, `logistics_dashboard.rs`, `logistics_metrics.rs`, `network_status.rs`, `rebuild.rs`, `reconciliation_status.rs`, `shipment_overview.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Src Projections module boundary
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible projections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. In a synthetic composition fixture, import each previously qualified child (`carrier_status.rs`, `cold_chain_status.rs`, `delivery_status.rs`, `distribution_status.rs`, `exception_status.rs`, `logistics_dashboard.rs`, `logistics_metrics.rs`, `network_status.rs`, `rebuild.rs`, `reconciliation_status.rs`, `shipment_overview.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
