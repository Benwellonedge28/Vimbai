<!-- Transfer Value Request completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the transfer value request contract for Pensions `actuarial_integration/valuations`. The pinned owner design declares `src/actuarial_integration/valuations/transfer_value_request.rs` at line 1223.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For transfer value request, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Transfer Value Request completeness evidence
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible transfer value request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `valuation_cutoff`, `assumption_edition`, `return_source` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
