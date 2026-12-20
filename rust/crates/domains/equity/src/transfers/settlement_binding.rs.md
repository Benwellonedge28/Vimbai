<!-- Equity settlement binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement binding contract for Equity `transfers`. The planned target `src/transfers/settlement_binding.rs` appears in the pinned master at source line 600.

# Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody; no external dispatch, physical control, or financial effect.

# Invariants

Authorized amount, register movement, cash receipt and journal posting are separate. Apply original scoped operation once, with exact units and no implicit shares from money alone. For settlement binding, preserve exact amount/currency and distinguish decision, independent observed settlement and qualified posting. Match owner receipt to original operation before changing verified outcome.

# Integration

~~~text
authorized register action and independently qualified receipts
   ↓
Equity settlement binding contract
   ↓
share reconciliation and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible settlement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityMismatch`, `ConsiderationUnverified`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `action_id`, `register_revision`, `quantity`, `cash_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Verify the settlement binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
