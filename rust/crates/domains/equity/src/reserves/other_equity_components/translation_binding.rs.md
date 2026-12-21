<!-- Equity translation binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the translation binding contract for Equity `reserves/other_equity_components`. The planned target `src/reserves/other_equity_components/translation_binding.rs` appears in the pinned master at source line 764.

# Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody; no external dispatch, physical control, or financial effect.

# Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. For translation binding, bind the reserves / other equity components record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
approved distribution decision and independent supporting balances
   ↓
Equity translation binding contract
   ↓
classification and settlement reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible translation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. Verify the translation binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
