<!-- Warehouse Placement Recommendation evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the warehouse placement recommendation contract for Inventory `intelligence/optimisation`. The pinned owner design declares `src/intelligence/optimisation/warehouse_placement_recommendation.rs` at line 2408.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. Carry warehouse placement recommendation as an explicit typed record of the intelligence / optimisation boundary, retaining its evidence status and original subject.

# Integration

~~~text
authorized stock snapshots and original evidence
   ↓
Warehouse Placement Recommendation evidence boundary
   ↓
qualified read, simulation or controlled migration
~~~

# Scalability

No semantic limit is imposed on eligible warehouse placement recommendation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available. Independently check this boundary: Two synthetic bins have identical labels but different location identifiers. A missing capacity record for one keeps that candidate unknown; do not combine their capacities or assign stock.
