<!-- Src Contractual Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contractual_math_validation.rs`, `deferred_payment.rs`, `indexed_payment.rs`, `lease_payment_arithmetic.rs`, `payment_adjustment.rs`, `profit_rate_arithmetic.rs`, `profit_sharing_arithmetic.rs`, `rental_payment_arithmetic.rs`, `scheduled_payment.rs`, `settlement_arithmetic.rs`. The pinned owner design declares `src/contractual_math/mod.rs` at line 807.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contractual_math_validation`, `deferred_payment`, `indexed_payment`, `lease_payment_arithmetic`, `payment_adjustment`, `profit_rate_arithmetic`, `profit_sharing_arithmetic`, `rental_payment_arithmetic`, `scheduled_payment`, `settlement_arithmetic`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `contractual_math_validation.rs`, `deferred_payment.rs`, `indexed_payment.rs`, `lease_payment_arithmetic.rs`, `payment_adjustment.rs`, `profit_rate_arithmetic.rs`, `profit_sharing_arithmetic.rs`, `rental_payment_arithmetic.rs`, `scheduled_payment.rs`, `settlement_arithmetic.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved contract terms and exact Calendar periods
   ↓
Src Contractual Math interface composition
   ↓
Payment and settlement arithmetic
~~~

# Scalability

No semantic limit is imposed on valid contractual math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `basis`, `period`, `amount_currency`, `method`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `contractual_math_validation.rs`, `deferred_payment.rs`, `indexed_payment.rs`, `lease_payment_arithmetic.rs`, `payment_adjustment.rs`, `profit_rate_arithmetic.rs`, `profit_sharing_arithmetic.rs`, `rental_payment_arithmetic.rs`, `scheduled_payment.rs`, `settlement_arithmetic.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
