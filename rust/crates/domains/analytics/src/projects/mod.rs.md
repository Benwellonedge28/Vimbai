<!-- Src Projects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completion_forecast.rs`, `cost_performance.rs`, `earned_value_reference.rs`, `project_budget_variance.rs`, `project_cost_analysis.rs`, `project_dataset.rs`, `project_performance.rs`, `project_profitability.rs`, `project_resource_utilisation.rs`, `project_revenue_analysis.rs`, `schedule_performance.rs`. The pinned owner design declares `src/projects/mod.rs` at line 2270.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Expose these mapped children: `completion_forecast.rs`, `cost_performance.rs`, `earned_value_reference.rs`, `project_budget_variance.rs`, `project_cost_analysis.rs`, `project_dataset.rs`, `project_performance.rs`, `project_profitability.rs`, `project_resource_utilisation.rs`, `project_revenue_analysis.rs`, `schedule_performance.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `completion_forecast.rs`, `cost_performance.rs`, `earned_value_reference.rs`, `project_budget_variance.rs`, `project_cost_analysis.rs`, `project_dataset.rs`, `project_performance.rs`, `project_profitability.rs`, `project_resource_utilisation.rs`, `project_revenue_analysis.rs`, `schedule_performance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified record owners and inventory/valuation evidence
   ↓
Src Projects interface composition
   ↓
historical asset and project analysis
~~~

# Scalability

No semantic limit is imposed on eligible projects module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written. For this module, compare closure over `completion_forecast.rs`, `cost_performance.rs`, `earned_value_reference.rs`, `project_budget_variance.rs`, `project_cost_analysis.rs`, `project_dataset.rs`, `project_performance.rs`, `project_profitability.rs`, `project_resource_utilisation.rs`, `project_revenue_analysis.rs`, `schedule_performance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
