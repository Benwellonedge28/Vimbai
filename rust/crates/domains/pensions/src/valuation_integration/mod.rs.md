<!-- Src Valuation Integration composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src valuation integration module surface and declared child composition, including `asset_valuation.rs`, `evidence.rs`, `measurement_basis.rs`, `obligation_valuation.rs`, `stale_valuation.rs`, `transfer_valuation.rs`, `valuation_comparison.rs`, `valuation_date.rs`, `valuation_reconciliation.rs`, `valuation_reference.rs`, `valuation_request.rs`. The pinned owner design declares `src/valuation_integration/mod.rs` at line 1326.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `asset_valuation.rs`, `evidence.rs`, `measurement_basis.rs`, `obligation_valuation.rs`, `settlement_valuation.rs`, `stale_valuation.rs`, `transfer_valuation.rs`, `valuation_comparison.rs`, `valuation_date.rs`, `valuation_reconciliation.rs`, `valuation_reference.rs`, `valuation_request.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `asset_valuation.rs`, `evidence.rs`, `measurement_basis.rs`, `obligation_valuation.rs`, `stale_valuation.rs`, `transfer_valuation.rs`, `valuation_comparison.rs`, `valuation_date.rs`, `valuation_reconciliation.rs`, `valuation_reference.rs`, `valuation_request.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Src Valuation Integration composition boundary
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible valuation integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. Exercise the composition with the verified neighboring interfaces `asset_valuation.rs`, `evidence.rs`, `measurement_basis.rs`, `obligation_valuation.rs`, `stale_valuation.rs`, `transfer_valuation.rs`, `valuation_comparison.rs`, `valuation_date.rs`, `valuation_reconciliation.rs`, `valuation_reference.rs`, `valuation_request.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
