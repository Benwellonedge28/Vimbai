<!-- Budget Enforcement; planned design only, no implementation claimed. -->

# Ownership

This file owns the budget enforcement contract for Monetization `resources/intelligence`. The pinned owner design declares `src/resources/intelligence/budget_enforcement.rs` at line 1490.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For budget enforcement, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits.

# Integration

~~~text
authorized subscription scope and verified usage observations
   ↓
Budget Enforcement
   ↓
commercial capacity evaluation
~~~

# Scalability

No semantic limit is imposed on eligible budget enforcement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two clients report the same metered event; it is counted once. Exhausted managed storage cannot block authorized local Book reads or exports. For the budget enforcement boundary, assert the named invariant without changing owner state; record missing coverage separately.
