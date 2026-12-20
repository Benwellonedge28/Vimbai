<!-- Src Annuities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annuity_context.rs`, `annuity_due.rs`, `annuity_future_value.rs`, `annuity_payment.rs`, `annuity_period_solver.rs`, `annuity_present_value.rs`, `annuity_rate_solver.rs`, `annuity_result.rs`, `annuity_validation.rs`, `declining_annuity.rs`, `deferred_annuity.rs`, `growing_annuity.rs`, `irregular_annuity.rs`, `ordinary_annuity.rs`. The pinned owner design declares `src/annuities/mod.rs` at line 549.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `annuity_context`, `annuity_due`, `annuity_future_value`, `annuity_payment`, `annuity_period_solver`, `annuity_present_value`, `annuity_rate_solver`, `annuity_result`, `annuity_validation`, `declining_annuity`, `deferred_annuity`, `growing_annuity`, `irregular_annuity`, `ordinary_annuity`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `annuity_context.rs`, `annuity_due.rs`, `annuity_future_value.rs`, `annuity_payment.rs`, `annuity_period_solver.rs`, `annuity_present_value.rs`, `annuity_rate_solver.rs`, `annuity_result.rs`, `annuity_validation.rs`, `declining_annuity.rs`, `deferred_annuity.rs`, `growing_annuity.rs`, `irregular_annuity.rs`, `ordinary_annuity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified amount, timing and periodic rate
   ↓
Src Annuities interface composition
   ↓
Annuity mathematical results
~~~

# Scalability

No semantic limit is imposed on valid annuities records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `amount_currency`, `rate`, `period_count`, `timing`, `method`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `annuity_context.rs`, `annuity_due.rs`, `annuity_future_value.rs`, `annuity_payment.rs`, `annuity_period_solver.rs`, `annuity_present_value.rs`, `annuity_rate_solver.rs`, `annuity_result.rs`, `annuity_validation.rs`, `declining_annuity.rs`, `deferred_annuity.rs`, `growing_annuity.rs`, `irregular_annuity.rs`, `ordinary_annuity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
