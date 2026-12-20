<!-- Src Rates interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annualised_rate.rs`, `continuously_compounded_rate.rs`, `effective_rate.rs`, `equivalent_rate.rs`, `fixed_rate.rs`, `floating_rate.rs`, `negative_rate.rs`, `nominal_rate.rs`, `periodic_rate.rs`, `rate_basis.rs`, `rate_cap.rs`, `rate_conversion.rs`, `rate_definition.rs`, `rate_floor.rs`, `rate_period.rs`, `rate_reset.rs`, `rate_spread.rs`, `rate_validation.rs`, `real_rate.rs`, `stepped_rate.rs`, `tiered_rate.rs`, `variable_rate.rs`, `zero_rate.rs`. The pinned owner design declares `src/rates/mod.rs` at line 432.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `annualised_rate`, `continuously_compounded_rate`, `effective_rate`, `equivalent_rate`, `fixed_rate`, `floating_rate`, `negative_rate`, `nominal_rate`, `periodic_rate`, `rate_basis`, `rate_cap`, `rate_conversion`, `rate_definition`, `rate_floor`, `rate_period`, `rate_reset`, `rate_spread`, `rate_validation`, `real_rate`, `stepped_rate`, `tiered_rate`, `variable_rate`, `zero_rate`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `annualised_rate.rs`, `continuously_compounded_rate.rs`, `effective_rate.rs`, `equivalent_rate.rs`, `fixed_rate.rs`, `floating_rate.rs`, `negative_rate.rs`, `nominal_rate.rs`, `periodic_rate.rs`, `rate_basis.rs`, `rate_cap.rs`, `rate_conversion.rs`, `rate_definition.rs`, `rate_floor.rs`, `rate_period.rs`, `rate_reset.rs`, `rate_spread.rs`, `rate_validation.rs`, `real_rate.rs`, `stepped_rate.rs`, `tiered_rate.rs`, `variable_rate.rs`, `zero_rate.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved terms and explicit numeric rates
   ↓
Src Rates interface composition
   ↓
Financial rate representations
~~~

# Scalability

No semantic limit is imposed on valid rates records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `rate`, `period`, `basis`, `frequency`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Zero-rate and discounted value (NotRun). A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. For this module, compare closure over `annualised_rate.rs`, `continuously_compounded_rate.rs`, `effective_rate.rs`, `equivalent_rate.rs`, `fixed_rate.rs`, `floating_rate.rs`, `negative_rate.rs`, `nominal_rate.rs`, `periodic_rate.rs`, `rate_basis.rs`, `rate_cap.rs`, `rate_conversion.rs`, `rate_definition.rs`, `rate_floor.rs`, `rate_period.rs`, `rate_reset.rs`, `rate_spread.rs`, `rate_validation.rs`, `real_rate.rs`, `stepped_rate.rs`, `tiered_rate.rs`, `variable_rate.rs`, `zero_rate.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
