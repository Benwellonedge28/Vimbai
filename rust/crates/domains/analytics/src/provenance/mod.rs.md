<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_evidence.rs`, `assumption_reference.rs`, `benchmark_evidence.rs`, `calculation_evidence.rs`, `calculation_lineage.rs`, `dataset_lineage.rs`, `evidence_completeness.rs`, `evidence_reference.rs`, `external_data_reference.rs`, `forecast_evidence.rs`, `methodology_reference.rs`, `observation_evidence.rs`, `provenance_manifest.rs`, `reconciliation_evidence.rs`, `source_licence.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_lineage.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 2860.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Trace the exact scoped input revisions and omitted populations. Distinguish not run, incomplete, complete empty and complete zero. An observation considered accurate can still belong to the wrong scope or period. Expose these mapped children: `accounting_evidence.rs`, `assumption_reference.rs`, `benchmark_evidence.rs`, `calculation_evidence.rs`, `calculation_lineage.rs`, `dataset_lineage.rs`, `evidence_completeness.rs`, `evidence_reference.rs`, `external_data_reference.rs`, `forecast_evidence.rs`, `methodology_reference.rs`, `observation_evidence.rs`, `provenance_manifest.rs`, `reconciliation_evidence.rs`, `source_licence.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_lineage.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `accounting_evidence.rs`, `assumption_reference.rs`, `benchmark_evidence.rs`, `calculation_evidence.rs`, `calculation_lineage.rs`, `dataset_lineage.rs`, `evidence_completeness.rs`, `evidence_reference.rs`, `external_data_reference.rs`, `forecast_evidence.rs`, `methodology_reference.rs`, `observation_evidence.rs`, `provenance_manifest.rs`, `reconciliation_evidence.rs`, `source_licence.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_lineage.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified versioned fact sources
   ↓
Src Provenance interface composition
   ↓
analytical lineage and publication gates
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `CoverageUnknown`, `GrainMismatch`, `Blocked`, `DisputedObservation`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SourceOwner`, `DatasetId`, `SnapshotId`, `ObservationRef`, `IssueCode`, `Scope`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. For a query of ten required inputs, nine available does not qualify a complete total. After all ten become available, ten observed zeroes publish VerifiedZero, not NotRun or Empty. For this module, compare closure over `accounting_evidence.rs`, `assumption_reference.rs`, `benchmark_evidence.rs`, `calculation_evidence.rs`, `calculation_lineage.rs`, `dataset_lineage.rs`, `evidence_completeness.rs`, `evidence_reference.rs`, `external_data_reference.rs`, `forecast_evidence.rs`, `methodology_reference.rs`, `observation_evidence.rs`, `provenance_manifest.rs`, `reconciliation_evidence.rs`, `source_licence.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_lineage.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
