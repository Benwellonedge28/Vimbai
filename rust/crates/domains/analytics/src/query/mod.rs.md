<!-- Src Query interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cancellation.rs`, `pagination.rs`, `planning/mod.rs`, `query.rs`, `query_budget.rs`, `query_context.rs`, `query_cost.rs`, `query_filter.rs`, `query_grouping.rs`, `query_ordering.rs`, `query_plan.rs`, `query_projection.rs`, `query_request.rs`, `query_result.rs`, `query_validation.rs`, `query_window.rs`. The pinned owner design declares `src/query/mod.rs` at line 836.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Expose these mapped children: `cancellation.rs`, `operations/`, `pagination.rs`, `planning/`, `query.rs`, `query_budget.rs`, `query_context.rs`, `query_cost.rs`, `query_filter.rs`, `query_grouping.rs`, `query_ordering.rs`, `query_plan.rs`, `query_projection.rs`, `query_request.rs`, `query_result.rs`, `query_validation.rs`, `query_window.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `cancellation.rs`, `pagination.rs`, `planning/mod.rs`, `query.rs`, `query_budget.rs`, `query_context.rs`, `query_cost.rs`, `query_filter.rs`, `query_grouping.rs`, `query_ordering.rs`, `query_plan.rs`, `query_projection.rs`, `query_request.rs`, `query_result.rs`, `query_validation.rs`, `query_window.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
structured authorized analytical request
   ↓
Src Query interface composition
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible query module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. For this module, compare closure over `cancellation.rs`, `pagination.rs`, `planning/mod.rs`, `query.rs`, `query_budget.rs`, `query_context.rs`, `query_cost.rs`, `query_filter.rs`, `query_grouping.rs`, `query_ordering.rs`, `query_plan.rs`, `query_projection.rs`, `query_request.rs`, `query_result.rs`, `query_validation.rs`, `query_window.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
