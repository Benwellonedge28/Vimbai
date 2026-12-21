<!-- Src Debt Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accrued_coupon.rs`, `bond_equivalent_yield.rs`, `clean_dirty_conversion.rs`, `coupon_accrual.rs`, `coupon_amount.rs`, `current_yield.rs`, `debt_math_validation.rs`, `discount_yield.rs`, `money_market_yield.rs`, `principal_math.rs`, `redemption_amount.rs`, `redemption_premium.rs`, `sinking_fund.rs`, `yield_to_call_solver.rs`, `yield_to_maturity_solver.rs`, `yield_to_put_solver.rs`, `zero_coupon_yield.rs`. The pinned owner design declares `src/debt_math/mod.rs` at line 650.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `accrued_coupon`, `bond_equivalent_yield`, `clean_dirty_conversion`, `coupon_accrual`, `coupon_amount`, `current_yield`, `debt_math_validation`, `discount_yield`, `issue_discount`, `money_market_yield`, `principal_math`, `redemption_amount`, `redemption_premium`, `sinking_fund`, `yield_to_call_solver`, `yield_to_maturity_solver`, `yield_to_put_solver`, `zero_coupon_yield`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `accrued_coupon.rs`, `bond_equivalent_yield.rs`, `clean_dirty_conversion.rs`, `coupon_accrual.rs`, `coupon_amount.rs`, `current_yield.rs`, `debt_math_validation.rs`, `discount_yield.rs`, `money_market_yield.rs`, `principal_math.rs`, `redemption_amount.rs`, `redemption_premium.rs`, `sinking_fund.rs`, `yield_to_call_solver.rs`, `yield_to_maturity_solver.rs`, `yield_to_put_solver.rs`, `zero_coupon_yield.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved terms and reference factors
   ↓
Src Debt Math interface composition
   ↓
Debt instrument mathematical results
~~~

# Scalability

No semantic limit is imposed on valid debt math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `instrument_ref`, `quote_basis`, `period`, `amount_currency`, `rate`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `accrued_coupon.rs`, `bond_equivalent_yield.rs`, `clean_dirty_conversion.rs`, `coupon_accrual.rs`, `coupon_amount.rs`, `current_yield.rs`, `debt_math_validation.rs`, `discount_yield.rs`, `money_market_yield.rs`, `principal_math.rs`, `redemption_amount.rs`, `redemption_premium.rs`, `sinking_fund.rs`, `yield_to_call_solver.rs`, `yield_to_maturity_solver.rs`, `yield_to_put_solver.rs`, `zero_coupon_yield.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
