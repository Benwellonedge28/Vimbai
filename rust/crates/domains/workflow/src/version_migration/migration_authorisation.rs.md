<!-- Migration Authorisation scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration authorisation contract for Workflow `version_migration`. The pinned owner design declares `src/version_migration/migration_authorisation.rs` at line 2815.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Qualify migration authorisation against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Migration Authorisation scoped contract
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible migration authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover. File-specific observation to verify: Qualify migration authorisation against current scoped entitlement, independent roles and immutable payload edition. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
