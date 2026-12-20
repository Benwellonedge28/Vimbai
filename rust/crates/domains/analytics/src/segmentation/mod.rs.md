<!-- Src Segmentation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cohort.rs`, `cohort_comparison.rs`, `cohort_definition.rs`, `cohort_entry.rs`, `cohort_exit.rs`, `cohort_history.rs`, `cohort_membership.rs`, `cohort_performance.rs`, `cohort_retention.rs`, `segment.rs`, `segment_comparison.rs`, `segment_contribution.rs`, `segment_definition.rs`, `segment_hierarchy.rs`, `segment_membership.rs`, `segment_performance.rs`, `segment_validation.rs`. The pinned owner design declares `src/segmentation/mod.rs` at line 2532.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Expose these mapped children: `cohort.rs`, `cohort_comparison.rs`, `cohort_definition.rs`, `cohort_entry.rs`, `cohort_exit.rs`, `cohort_history.rs`, `cohort_membership.rs`, `cohort_performance.rs`, `cohort_retention.rs`, `segment.rs`, `segment_comparison.rs`, `segment_contribution.rs`, `segment_definition.rs`, `segment_hierarchy.rs`, `segment_membership.rs`, `segment_performance.rs`, `segment_validation.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `cohort.rs`, `cohort_comparison.rs`, `cohort_definition.rs`, `cohort_entry.rs`, `cohort_exit.rs`, `cohort_history.rs`, `cohort_membership.rs`, `cohort_performance.rs`, `cohort_retention.rs`, `segment.rs`, `segment_comparison.rs`, `segment_contribution.rs`, `segment_definition.rs`, `segment_hierarchy.rs`, `segment_membership.rs`, `segment_performance.rs`, `segment_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
structured authorized analytical request
   ↓
Src Segmentation interface composition
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible segmentation module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. For this module, compare closure over `cohort.rs`, `cohort_comparison.rs`, `cohort_definition.rs`, `cohort_entry.rs`, `cohort_exit.rs`, `cohort_history.rs`, `cohort_membership.rs`, `cohort_performance.rs`, `cohort_retention.rs`, `segment.rs`, `segment_comparison.rs`, `segment_contribution.rs`, `segment_definition.rs`, `segment_hierarchy.rs`, `segment_membership.rs`, `segment_performance.rs`, `segment_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
