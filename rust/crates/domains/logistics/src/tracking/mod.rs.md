<!-- Tracking; planned design only, no implementation claimed. -->

# Ownership

This file owns the tracking module public surface, including chronology.rs, duplicate_detection.rs, freshness.rs, reconciliation.rs, source_confidence.rs, tracking_event.rs, tracking_reference.rs, tracking_source.rs. The pinned owner design declares `src/tracking/mod.rs` at line 1520.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. Expose the mapped child interfaces: `chronology.rs`, `duplicate_detection.rs`, `freshness.rs`, `milestones/`, `observations/`, `reconciliation.rs`, `source_confidence.rs`, `tracking_event.rs`, `tracking_reference.rs`, `tracking_source.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Tracking
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible tracking module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. For tracking, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for chronology.rs, duplicate_detection.rs, freshness.rs, reconciliation.rs, source_confidence.rs, tracking_event.rs, tracking_reference.rs, tracking_source.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
