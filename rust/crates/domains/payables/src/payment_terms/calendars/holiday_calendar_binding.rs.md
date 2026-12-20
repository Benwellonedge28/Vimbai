<!-- Payables holiday calendar binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the holiday calendar binding contract for Payables `payment_terms/calendars`. The planned target `src/payment_terms/calendars/holiday_calendar_binding.rs` appears in the pinned master at source line 1002.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Carry holiday calendar binding with the exact named payment terms / calendars record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
original issued document and independently approved changes
   ↓
Payables holiday calendar binding contract
   ↓
reviewed corrections and contractual timing
~~~

# Scalability

No semantic limit is imposed on eligible holiday calendar binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence. Verify the holiday calendar binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
