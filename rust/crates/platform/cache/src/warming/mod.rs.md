<!-- Src Warming interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `access_pattern_binding.rs`, `candidate_selection.rs`, `namespace_warming.rs`, `prefetch_authorisation.rs`, `prefetch_budget.rs`, `prefetch_policy.rs`, `prefetch_receipt.rs`, `prefetch_request.rs`, `scheduled_warming.rs`, `startup_warming.rs`, `warming_budget.rs`, `warming_cancellation.rs`, `warming_checkpoint.rs`, `warming_plan.rs`, `warming_policy.rs`, `warming_receipt.rs`, `warming_request.rs`, `workload_warming.rs`. The pinned owner design declares `src/warming/mod.rs` at line 1475.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. Expose the mapped local interfaces: `access_pattern_binding.rs`, `candidate_selection.rs`, `namespace_warming.rs`, `prefetch_authorisation.rs`, `prefetch_budget.rs`, `prefetch_execution.rs`, `prefetch_policy.rs`, `prefetch_receipt.rs`, `prefetch_request.rs`, `scheduled_warming.rs`, `startup_warming.rs`, `warming_budget.rs`, `warming_cancellation.rs`, `warming_checkpoint.rs`, `warming_plan.rs`, `warming_policy.rs`, `warming_receipt.rs`, `warming_request.rs`, `workload_warming.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `access_pattern_binding.rs`, `candidate_selection.rs`, `namespace_warming.rs`, `prefetch_authorisation.rs`, `prefetch_budget.rs`, `prefetch_policy.rs`, `prefetch_receipt.rs`, `prefetch_request.rs`, `scheduled_warming.rs`, `startup_warming.rs`, `warming_budget.rs`, `warming_cancellation.rs`, `warming_checkpoint.rs`, `warming_plan.rs`, `warming_policy.rs`, `warming_receipt.rs`, `warming_request.rs`, `workload_warming.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Src Warming interface composition
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible warming module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A 600-item tenant workload hits its configured budget; another tenant can still load. Evicted values remain available at their source, and duplicate lookup does not duplicate refresh work. For this module, compare closure over `access_pattern_binding.rs`, `candidate_selection.rs`, `namespace_warming.rs`, `prefetch_authorisation.rs`, `prefetch_budget.rs`, `prefetch_policy.rs`, `prefetch_receipt.rs`, `prefetch_request.rs`, `scheduled_warming.rs`, `startup_warming.rs`, `warming_budget.rs`, `warming_cancellation.rs`, `warming_checkpoint.rs`, `warming_plan.rs`, `warming_policy.rs`, `warming_receipt.rs`, `warming_request.rs`, `workload_warming.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
