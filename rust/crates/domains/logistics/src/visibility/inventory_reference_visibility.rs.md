<!-- Logistics inventory reference visibility contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the inventory reference visibility contract for Logistics `visibility`. The planned target `src/visibility/inventory_reference_visibility.rs` appears in the pinned master at source line 1556.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. Keep inventory reference visibility scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Logistics inventory reference visibility contract
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible inventory reference visibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. Verify the inventory reference visibility result tracks its own scoped evidence; an unavailable owner result stays unresolved.
