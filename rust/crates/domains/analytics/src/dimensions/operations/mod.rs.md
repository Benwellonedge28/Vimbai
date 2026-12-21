<!-- Src Dimensions Operations composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dimensions operations module surface and declared child composition, including `dice.rs`, `drill_down.rs`, `drill_through.rs`, `drill_up.rs`, `hierarchy_rollup.rs`, `pivot.rs`, `slice.rs`. The pinned owner design declares `src/dimensions/operations/mod.rs` at line 640.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Expose these mapped children: `dice.rs`, `drill_down.rs`, `drill_through.rs`, `drill_up.rs`, `hierarchy_rollup.rs`, `pivot.rs`, `slice.rs`. Module import does not execute work. Keep the previously verified interfaces `dice.rs`, `drill_down.rs`, `drill_through.rs`, `drill_up.rs`, `hierarchy_rollup.rs`, `pivot.rs`, `slice.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
structured authorized analytical request
   ↓
Src Dimensions Operations composition boundary
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible dimensions / operations module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. Exercise the composition with the verified neighboring interfaces `dice.rs`, `drill_down.rs`, `drill_through.rs`, `drill_up.rs`, `hierarchy_rollup.rs`, `pivot.rs`, `slice.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
