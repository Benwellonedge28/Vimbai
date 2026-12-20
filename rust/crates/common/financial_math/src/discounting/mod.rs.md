<!-- Src Discounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compound_discount.rs`, `continuous_discount.rs`, `curve_based_discount.rs`, `dated_discount.rs`, `discount_context.rs`, `discount_factor.rs`, `discount_factor_conversion.rs`, `discount_schedule.rs`, `discount_validation.rs`, `periodic_discount.rs`, `simple_discount.rs`, `variable_rate_discount.rs`. The pinned owner design declares `src/discounting/mod.rs` at line 516.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `compound_discount`, `continuous_discount`, `curve_based_discount`, `dated_discount`, `discount_context`, `discount_factor`, `discount_factor_conversion`, `discount_schedule`, `discount_validation`, `periodic_discount`, `simple_discount`, `variable_rate_discount`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `compound_discount.rs`, `continuous_discount.rs`, `curve_based_discount.rs`, `dated_discount.rs`, `discount_context.rs`, `discount_factor.rs`, `discount_factor_conversion.rs`, `discount_schedule.rs`, `discount_validation.rs`, `periodic_discount.rs`, `simple_discount.rs`, `variable_rate_discount.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved financial rates and curve references
   ↓
Src Discounting interface composition
   ↓
Financial discount factors
~~~

# Scalability

No semantic limit is imposed on valid discounting records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `input_ref`, `method_rev`, `period`, `factor`, `precision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Zero-rate and discounted value (NotRun). A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. For this module, compare closure over `compound_discount.rs`, `continuous_discount.rs`, `curve_based_discount.rs`, `dated_discount.rs`, `discount_context.rs`, `discount_factor.rs`, `discount_factor_conversion.rs`, `discount_schedule.rs`, `discount_validation.rs`, `periodic_discount.rs`, `simple_discount.rs`, `variable_rate_discount.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
