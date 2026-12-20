<!-- Supply disruption scenario; planned design only, no implementation claimed. -->

# Ownership

This file owns the supply disruption scenario contract for Inventory `intelligence/simulation`. The pinned owner design declares `src/intelligence/simulation/supply_disruption_scenario.rs` at line 2417.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. For supply disruption scenario, qualify owner, unit, scope, freshness and approved revisions and keep forecasts, eligible stock and reserved stock separately typed.

# Integration

~~~text
authorized stock snapshots and original evidence
   ↓
Supply disruption scenario
   ↓
qualified read, simulation or controlled migration
~~~

# Scalability

No semantic limit is imposed on eligible supply disruption scenario work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available. For supply disruption scenario, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.
