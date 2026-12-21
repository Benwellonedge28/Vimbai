<!-- Withdrawal Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the withdrawal reference contract for Pensions `actuarial_integration/assumptions`. The pinned owner design declares `src/actuarial_integration/assumptions/withdrawal_reference.rs` at line 1211.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For withdrawal reference, pin the actuarial integration / assumptions record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Withdrawal Reference evidence boundary
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible withdrawal reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. At the withdrawal reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Keep verified zero separate from expected or missing returns. Compare source result, not an inferred write.
