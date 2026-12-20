<!-- Src Affordability Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src affordability resilience module surface and declared child composition, including `affordability_margin.rs`, `expenditure_shock.rs`, `income_interruption.rs`, `reserve_requirement.rs`. The pinned owner design declares `src/affordability/resilience/mod.rs` at line 666.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `affordability_margin.rs`, `expenditure_shock.rs`, `income_interruption.rs`, `reserve_requirement.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `affordability_margin.rs`, `expenditure_shock.rs`, `income_interruption.rs`, `reserve_requirement.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified cash and obligations plus user assumptions
   ↓
Src Affordability Resilience composition boundary
   ↓
scoped planning review
~~~

# Scalability

No semantic limit is imposed on eligible affordability / resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Exercise the composition with the verified neighboring interfaces `affordability_margin.rs`, `expenditure_shock.rs`, `income_interruption.rs`, `reserve_requirement.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
