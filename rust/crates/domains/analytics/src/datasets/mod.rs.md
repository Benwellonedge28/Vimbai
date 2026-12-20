<!-- Src Datasets module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named datasets module interfaces, including `dataset.rs`, `dataset_completeness.rs`, `dataset_definition.rs`, `dataset_freshness.rs`, `dataset_lineage.rs`, `dataset_partition.rs`, `dataset_reference.rs`, `dataset_schema.rs`, `dataset_snapshot.rs`, `dataset_version.rs`. The pinned owner design declares `src/datasets/mod.rs` at line 563.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Trace the exact scoped input revisions and omitted populations. Distinguish not run, incomplete, complete empty and complete zero. An observation considered accurate can still belong to the wrong scope or period. Expose these mapped children: `dataset.rs`, `dataset_completeness.rs`, `dataset_definition.rs`, `dataset_freshness.rs`, `dataset_lineage.rs`, `dataset_partition.rs`, `dataset_reference.rs`, `dataset_schema.rs`, `dataset_snapshot.rs`, `dataset_version.rs`, `sources/`, `transformations/`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `dataset.rs`, `dataset_completeness.rs`, `dataset_definition.rs`, `dataset_freshness.rs`, `dataset_lineage.rs`, `dataset_partition.rs`, `dataset_reference.rs`, `dataset_schema.rs`, `dataset_snapshot.rs`, `dataset_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified versioned fact sources
   ↓
Src Datasets module boundary
   ↓
analytical lineage and publication gates
~~~

# Scalability

No semantic limit is imposed on eligible datasets module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `CoverageUnknown`, `GrainMismatch`, `Blocked`, `DisputedObservation`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SourceOwner`, `DatasetId`, `SnapshotId`, `ObservationRef`, `IssueCode`, `Scope`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. For a query of ten required inputs, nine available does not qualify a complete total. After all ten become available, ten observed zeroes publish VerifiedZero, not NotRun or Empty. In a synthetic composition fixture, import each previously qualified child (`dataset.rs`, `dataset_completeness.rs`, `dataset_definition.rs`, `dataset_freshness.rs`, `dataset_lineage.rs`, `dataset_partition.rs`, `dataset_reference.rs`, `dataset_schema.rs`, `dataset_snapshot.rs`, `dataset_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
