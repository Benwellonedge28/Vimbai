<!-- Src Resources Intelligence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named intelligence module interfaces, including `budget_enforcement.rs`, `inference_policy.rs`, `inference_usage.rs`, `provider_cost.rs`. The pinned owner design declares `src/resources/intelligence/mod.rs` at line 1486.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. Expose the mapped local interfaces: `budget_enforcement.rs`, `inference_policy.rs`, `inference_usage.rs`, `provider_cost.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `budget_enforcement.rs`, `inference_policy.rs`, `inference_usage.rs`, `provider_cost.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized subscription scope and verified usage observations
   ↓
Src Resources Intelligence module boundary
   ↓
commercial capacity evaluation
~~~

# Scalability

No semantic limit is imposed on eligible resources / intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two clients report the same metered event; it is counted once. Exhausted managed storage cannot block authorized local Book reads or exports. In a synthetic composition fixture, import each previously qualified child (`budget_enforcement.rs`, `inference_policy.rs`, `inference_usage.rs`, `provider_cost.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
