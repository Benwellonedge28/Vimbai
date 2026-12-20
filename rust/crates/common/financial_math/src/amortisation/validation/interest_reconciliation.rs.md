<!-- Financial_Math interest reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interest reconciliation contract in Financial Math `amortisation/validation`. Planned Rust target: `src/amortisation/validation/interest_reconciliation.rs`. See pinned Financial Math design at source line 607. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Compare compatible basis/period and exact or declared approximation bounds. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Calculated schedules and qualified fixtures
   ↓
Financial_Math interest reconciliation contract
   ↓
Schedule reconciliation checks
~~~

# Scalability

No semantic limit is imposed on valid amortisation/validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `schedule_ref`, `check`, `expected`, `observed`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Amortisation, residual and payment timing (NotRun).** For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. Verify the interest reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
