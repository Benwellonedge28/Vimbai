<!-- Src Amortisation Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `balance_reconciliation.rs`, `interest_reconciliation.rs`, `payment_reconciliation.rs`, `schedule_validation.rs`. The pinned owner design declares `src/amortisation/validation/mod.rs` at line 612.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `balance_reconciliation`, `interest_reconciliation`, `payment_reconciliation`, `schedule_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Expose each previously verified child interface only in its declared role: `balance_reconciliation.rs`, `interest_reconciliation.rs`, `payment_reconciliation.rs`, `schedule_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Calculated schedules and qualified fixtures
   ↓
Src Amortisation Validation module boundary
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

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. In a synthetic composition fixture, import each previously qualified child (`balance_reconciliation.rs`, `interest_reconciliation.rs`, `payment_reconciliation.rs`, `schedule_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
