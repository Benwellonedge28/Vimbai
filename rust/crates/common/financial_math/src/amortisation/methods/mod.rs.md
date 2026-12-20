<!-- Src Amortisation Methods interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `balloon_payment.rs`, `bullet_payment.rs`, `custom_payment.rs`, `equal_payment.rs`, `equal_principal.rs`, `graduated_payment.rs`, `interest_only.rs`, `negative_amortisation.rs`, `variable_payment.rs`. The pinned owner design declares `src/amortisation/methods/mod.rs` at line 589.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `balloon_payment`, `bullet_payment`, `custom_payment`, `equal_payment`, `equal_principal`, `graduated_payment`, `interest_only`, `negative_amortisation`, `variable_payment`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `balloon_payment.rs`, `bullet_payment.rs`, `custom_payment.rs`, `equal_payment.rs`, `equal_principal.rs`, `graduated_payment.rs`, `interest_only.rs`, `negative_amortisation.rs`, `variable_payment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved schedule/payment method
   ↓
Src Amortisation Methods interface composition
   ↓
Amortisation row calculations
~~~

# Scalability

No semantic limit is imposed on valid amortisation/methods records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `schedule_id`, `method`, `amount_currency`, `period`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `balloon_payment.rs`, `bullet_payment.rs`, `custom_payment.rs`, `equal_payment.rs`, `equal_principal.rs`, `graduated_payment.rs`, `interest_only.rs`, `negative_amortisation.rs`, `variable_payment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
