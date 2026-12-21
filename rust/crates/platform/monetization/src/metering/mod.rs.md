<!-- Src Metering interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregation.rs`, `cost_attribution.rs`, `deduplication.rs`, `measurement.rs`, `meter.rs`, `rating.rs`, `reconciliation.rs`, `repository.rs`, `reservation.rs`, `settlement.rs`, `usage_event.rs`, `usage_statement.rs`. The pinned owner design declares `src/metering/mod.rs` at line 1509.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. Expose the mapped local interfaces: `aggregation.rs`, `cost_attribution.rs`, `deduplication.rs`, `measurement.rs`, `meter.rs`, `privacy.rs`, `rating.rs`, `reconciliation.rs`, `registry.rs`, `repository.rs`, `reservation.rs`, `settlement.rs`, `usage_event.rs`, `usage_statement.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `aggregation.rs`, `cost_attribution.rs`, `deduplication.rs`, `measurement.rs`, `meter.rs`, `rating.rs`, `reconciliation.rs`, `repository.rs`, `reservation.rs`, `settlement.rs`, `usage_event.rs`, `usage_statement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized subscription scope and verified usage observations
   ↓
Src Metering interface composition
   ↓
commercial capacity evaluation
~~~

# Scalability

No semantic limit is imposed on eligible metering module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two clients report the same metered event; it is counted once. Exhausted managed storage cannot block authorized local Book reads or exports. For this module, compare closure over `aggregation.rs`, `cost_attribution.rs`, `deduplication.rs`, `measurement.rs`, `meter.rs`, `rating.rs`, `reconciliation.rs`, `repository.rs`, `reservation.rs`, `settlement.rs`, `usage_event.rs`, `usage_statement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
