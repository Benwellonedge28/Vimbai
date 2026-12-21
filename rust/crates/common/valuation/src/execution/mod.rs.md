<!-- Src Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_valuation.rs`, `execution_budget.rs`, `execution_plan.rs`, `execution_status.rs`, `incremental_valuation.rs`, `result_invalidation.rs`, `valuation_engine.rs`. The pinned owner design declares `src/execution/mod.rs` at line 1023.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. Expose only the mapped local interfaces: `batch_valuation.rs`, `cancellation_contract.rs`, `dependency_tracking.rs`, `execution_budget.rs`, `execution_checkpoint.rs`, `execution_context.rs`, `execution_failure.rs`, `execution_plan.rs`, `execution_receipt.rs`, `execution_request.rs`, `execution_status.rs`, `incremental_valuation.rs`, `result_invalidation.rs`, `valuation_engine.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `batch_valuation.rs`, `execution_budget.rs`, `execution_plan.rs`, `execution_status.rs`, `incremental_valuation.rs`, `result_invalidation.rs`, `valuation_engine.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved valuation request and isolated model providers
   ↓
Src Execution interface composition
   ↓
reviewable valuation evidence and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A downside scenario produces USD80 versus base USD100; both remain estimates, and neither creates a journal without a separately recognized event and receipt. For this module, compare closure over `batch_valuation.rs`, `execution_budget.rs`, `execution_plan.rs`, `execution_status.rs`, `incremental_valuation.rs`, `result_invalidation.rs`, `valuation_engine.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
