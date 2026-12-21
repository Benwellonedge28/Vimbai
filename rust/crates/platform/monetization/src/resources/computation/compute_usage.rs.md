<!-- Resources / compute usage; planned design only, no implementation claimed. -->

# Ownership

This file owns the compute usage contract for Monetization `resources/computation`. The planned target `src/resources/computation/compute_usage.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1483.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For compute usage, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
authorized subscription scope and verified usage observations
   ↓
Resources / compute usage
   ↓
commercial capacity evaluation
~~~

# Scalability

No semantic limit is imposed on eligible compute usage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resources/computation/compute_usage.rs, use an isolated fixture for this contract: For compute usage, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
