<!-- Operational Change Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the operational change evidence contract for Inventory `security/evidence`. The pinned owner design declares `src/security/evidence/operational_change_evidence.rs` at line 2782.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. Link qualified operational change evidence to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
authorized stock snapshots and original evidence
   ↓
Operational Change Evidence
   ↓
qualified read, simulation or controlled migration
~~~

# Scalability

No semantic limit is imposed on eligible operational change evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available. For the operational change evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
