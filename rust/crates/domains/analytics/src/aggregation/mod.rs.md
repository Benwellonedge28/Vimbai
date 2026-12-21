<!-- Src Aggregation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src aggregation module surface and declared child composition, including `aggregation_context.rs`, `aggregation_precision.rs`, `aggregation_request.rs`, `aggregation_result.rs`, `aggregation_validation.rs`, `consolidation_reference.rs`, `currency_aggregation.rs`, `distinct_aggregation.rs`, `grouping.rs`, `hierarchical_rollup.rs`, `merge_contract.rs`, `partial_aggregation.rs`, `ratio_aggregation.rs`, `temporal_aggregation.rs`, `weighted_aggregation.rs`. The pinned owner design declares `src/aggregation/mod.rs` at line 884.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Expose these mapped children: `aggregation_context.rs`, `aggregation_precision.rs`, `aggregation_request.rs`, `aggregation_result.rs`, `aggregation_validation.rs`, `consolidation_reference.rs`, `currency_aggregation.rs`, `distinct_aggregation.rs`, `grouping.rs`, `hierarchical_rollup.rs`, `merge_contract.rs`, `partial_aggregation.rs`, `ratio_aggregation.rs`, `temporal_aggregation.rs`, `weighted_aggregation.rs`. Module import does not execute work. Keep the previously verified interfaces `aggregation_context.rs`, `aggregation_precision.rs`, `aggregation_request.rs`, `aggregation_result.rs`, `aggregation_validation.rs`, `consolidation_reference.rs`, `currency_aggregation.rs`, `distinct_aggregation.rs`, `grouping.rs`, `hierarchical_rollup.rs`, `merge_contract.rs`, `partial_aggregation.rs`, `ratio_aggregation.rs`, `temporal_aggregation.rs`, `weighted_aggregation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
structured authorized analytical request
   ↓
Src Aggregation composition boundary
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible aggregation module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. Exercise the composition with the verified neighboring interfaces `aggregation_context.rs`, `aggregation_precision.rs`, `aggregation_request.rs`, `aggregation_result.rs`, `aggregation_validation.rs`, `consolidation_reference.rs`, `currency_aggregation.rs`, `distinct_aggregation.rs`, `grouping.rs`, `hierarchical_rollup.rs`, `merge_contract.rs`, `partial_aggregation.rs`, `ratio_aggregation.rs`, `temporal_aggregation.rs`, `weighted_aggregation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
