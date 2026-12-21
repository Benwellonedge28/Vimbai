<!-- Valuations module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial integration / valuations module surface contract for Pensions `actuarial_integration/valuations`. The pinned owner design declares `src/actuarial_integration/valuations/mod.rs` at line 1219.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `annuity_request.rs`, `commutation_request.rs`, `defined_benefit_request.rs`, `demographic_request.rs`, `funding_request.rs`, `projected_unit_credit_request.rs`, `transfer_value_request.rs`. Importing the module does not advance a business state. Verify these unchanged named child design contracts: `funding_request.rs`, `projected_unit_credit_request.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Valuations module composition
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible actuarial integration / valuations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. Exercise `funding_request.rs`, `projected_unit_credit_request.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
