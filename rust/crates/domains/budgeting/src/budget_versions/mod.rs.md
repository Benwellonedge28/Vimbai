<!-- Src Budget Versions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approved_budget.rs`, `baseline_snapshot.rs`, `budget_version.rs`, `forecast_budget.rs`, `original_budget.rs`, `revised_budget.rs`, `scenario_budget_reference.rs`, `version_comparison.rs`, `version_dependency.rs`, `version_history.rs`, `version_publication.rs`, `version_supersession.rs`, `working_budget.rs`. The pinned owner design declares `src/budget_versions/mod.rs` at line 1535.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `approved_budget.rs`, `baseline_snapshot.rs`, `budget_version.rs`, `forecast_budget.rs`, `original_budget.rs`, `revised_budget.rs`, `scenario_budget_reference.rs`, `version_comparison.rs`, `version_dependency.rs`, `version_history.rs`, `version_publication.rs`, `version_supersession.rs`, `working_budget.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `approved_budget.rs`, `baseline_snapshot.rs`, `budget_version.rs`, `forecast_budget.rs`, `original_budget.rs`, `revised_budget.rs`, `scenario_budget_reference.rs`, `version_comparison.rs`, `version_dependency.rs`, `version_history.rs`, `version_publication.rs`, `version_supersession.rs`, `working_budget.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Src Budget Versions interface composition
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible budget versions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. For this module, compare closure over `approved_budget.rs`, `baseline_snapshot.rs`, `budget_version.rs`, `forecast_budget.rs`, `original_budget.rs`, `revised_budget.rs`, `scenario_budget_reference.rs`, `version_comparison.rs`, `version_dependency.rs`, `version_history.rs`, `version_publication.rs`, `version_supersession.rs`, `working_budget.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
