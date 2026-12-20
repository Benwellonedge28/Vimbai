<!-- Src Planning Integration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named integration module interfaces, including `accounting_binding.rs`, `budget_binding.rs`, `forecast_binding.rs`, `investment_binding.rs`, `treasury_binding.rs`. The pinned owner design declares `src/planning/integration/mod.rs` at line 486.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `accounting_binding.rs`, `budget_binding.rs`, `forecast_binding.rs`, `investment_binding.rs`, `treasury_binding.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `accounting_binding.rs`, `budget_binding.rs`, `forecast_binding.rs`, `investment_binding.rs`, `treasury_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified cash and obligations plus user assumptions
   ↓
Src Planning Integration module boundary
   ↓
scoped planning review
~~~

# Scalability

No semantic limit is imposed on eligible planning / integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. In a synthetic composition fixture, import each previously qualified child (`accounting_binding.rs`, `budget_binding.rs`, `forecast_binding.rs`, `investment_binding.rs`, `treasury_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
