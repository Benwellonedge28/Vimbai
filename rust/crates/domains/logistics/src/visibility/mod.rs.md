<!-- Src Visibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carrier_visibility.rs`, `consignment_visibility.rs`, `data_freshness.rs`, `delay_prediction_reference.rs`, `estimated_arrival_reference.rs`, `expected_arrival.rs`, `inventory_reference_visibility.rs`, `milestone_status.rs`, `network_visibility.rs`, `participant_disclosure.rs`, `shipment_visibility.rs`, `validation.rs`. The pinned owner design declares `src/visibility/mod.rs` at line 1552.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. Expose the mapped child interfaces: `carrier_visibility.rs`, `consignment_visibility.rs`, `data_freshness.rs`, `delay_prediction_reference.rs`, `estimated_arrival_reference.rs`, `expected_arrival.rs`, `inventory_reference_visibility.rs`, `milestone_status.rs`, `network_visibility.rs`, `participant_disclosure.rs`, `shipment_visibility.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `carrier_visibility.rs`, `consignment_visibility.rs`, `data_freshness.rs`, `delay_prediction_reference.rs`, `estimated_arrival_reference.rs`, `expected_arrival.rs`, `inventory_reference_visibility.rs`, `milestone_status.rs`, `network_visibility.rs`, `participant_disclosure.rs`, `shipment_visibility.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Src Visibility interface composition
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible visibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. For this module, compare closure over `carrier_visibility.rs`, `consignment_visibility.rs`, `data_freshness.rs`, `delay_prediction_reference.rs`, `estimated_arrival_reference.rs`, `expected_arrival.rs`, `inventory_reference_visibility.rs`, `milestone_status.rs`, `network_visibility.rs`, `participant_disclosure.rs`, `shipment_visibility.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
