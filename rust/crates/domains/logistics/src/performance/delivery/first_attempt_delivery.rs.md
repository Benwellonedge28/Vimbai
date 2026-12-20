<!-- Logistics first attempt delivery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the first attempt delivery contract for Logistics `performance/delivery`. The planned target `src/performance/delivery/first_attempt_delivery.rs` appears in the pinned master at source line 2222.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Location or timestamp alone does not establish completion, custody or business acceptance. Separate observed and estimated milestones, preserve privacy and qualify snapshot and continuation. Never disclose protected real-time positions outside participant scope. For first attempt delivery use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence

# Integration

~~~text
authorized shipment facts and independent source clocks
   ↓
Logistics first attempt delivery contract
   ↓
scoped visibility and performance review
~~~

# Scalability

No semantic limit is imposed on eligible first attempt delivery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `ObservationStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ObservationId`, `ConsignmentId`, `LegId`, `ObservedAt`, `RecordedAt`, `SourceRef`, `SnapshotId`, `Coverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Report 501 scoped records under a frozen authorized cutoff. A stale location is labelled as such; incomplete pages cannot turn unverified consignments into delivered counts. Check the first attempt delivery boundary against the named owner proof.
