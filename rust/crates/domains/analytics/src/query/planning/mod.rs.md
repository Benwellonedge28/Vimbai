<!-- Src Query Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `execution_strategy.rs`, `logical_plan.rs`, `partition_selection.rs`, `physical_requirements.rs`, `predicate_pushdown.rs`, `projection_pushdown.rs`. The pinned owner design declares `src/query/planning/mod.rs` at line 865.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Expose these mapped children: `execution_strategy.rs`, `logical_plan.rs`, `partition_selection.rs`, `physical_requirements.rs`, `predicate_pushdown.rs`, `projection_pushdown.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `execution_strategy.rs`, `logical_plan.rs`, `partition_selection.rs`, `physical_requirements.rs`, `predicate_pushdown.rs`, `projection_pushdown.rs`. Importing the group dispatches no work.

# Integration

~~~text
structured authorized analytical request
   ↓
Src Query Planning module boundary
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible query / planning module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. In a synthetic composition fixture, import each previously qualified child (`execution_strategy.rs`, `logical_plan.rs`, `partition_selection.rs`, `physical_requirements.rs`, `predicate_pushdown.rs`, `projection_pushdown.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
