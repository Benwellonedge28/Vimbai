<!-- Src Pension Obligations composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src pension obligations module surface and declared child composition, including `accrued_benefit_obligation.rs`, `contingent_obligation.rs`, `contribution_obligation.rs`, `deferred_obligation.rs`, `defined_benefit_obligation.rs`, `guaranteed_obligation.rs`, `obligation_history.rs`, `obligation_movements.rs`, `obligation_reconciliation.rs`, `obligation_reference.rs`, `projected_benefit_obligation.rs`. The pinned owner design declares `src/pension_obligations/mod.rs` at line 1151.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `accrued_benefit_obligation.rs`, `contingent_obligation.rs`, `contribution_obligation.rs`, `deferred_obligation.rs`, `defined_benefit_obligation.rs`, `disability_obligation.rs`, `guaranteed_obligation.rs`, `obligation_history.rs`, `obligation_movements.rs`, `obligation_reconciliation.rs`, `obligation_reference.rs`, `obligation_settlement.rs`, `projected_benefit_obligation.rs`, `survivor_obligation.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `accrued_benefit_obligation.rs`, `contingent_obligation.rs`, `contribution_obligation.rs`, `deferred_obligation.rs`, `defined_benefit_obligation.rs`, `guaranteed_obligation.rs`, `obligation_history.rs`, `obligation_movements.rs`, `obligation_reconciliation.rs`, `obligation_reference.rs`, `projected_benefit_obligation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Src Pension Obligations composition boundary
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible pension obligations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. Exercise the composition with the verified neighboring interfaces `accrued_benefit_obligation.rs`, `contingent_obligation.rs`, `contribution_obligation.rs`, `deferred_obligation.rs`, `defined_benefit_obligation.rs`, `guaranteed_obligation.rs`, `obligation_history.rs`, `obligation_movements.rs`, `obligation_reconciliation.rs`, `obligation_reference.rs`, `projected_benefit_obligation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
