<!-- Src Compounding interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compounding_convention.rs`, `compounding_factor.rs`, `compounding_frequency.rs`, `compounding_schedule.rs`, `compounding_validation.rs`, `continuous_compounding.rs`, `discrete_compounding.rs`, `equivalent_compounding.rs`, `irregular_compounding.rs`, `variable_compounding.rs`. The pinned owner design declares `src/compounding/mod.rs` at line 492.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `compounding_convention`, `compounding_factor`, `compounding_frequency`, `compounding_schedule`, `compounding_validation`, `continuous_compounding`, `discrete_compounding`, `equivalent_compounding`, `irregular_compounding`, `variable_compounding`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `compounding_convention.rs`, `compounding_factor.rs`, `compounding_frequency.rs`, `compounding_schedule.rs`, `compounding_validation.rs`, `continuous_compounding.rs`, `discrete_compounding.rs`, `equivalent_compounding.rs`, `irregular_compounding.rs`, `variable_compounding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Typed rates, periods and approved conventions
   ↓
Src Compounding interface composition
   ↓
Growth factors
~~~

# Scalability

No semantic limit is imposed on valid compounding records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `rate`, `basis`, `frequency`, `periods`, `factor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Zero-rate and discounted value (NotRun). A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. For this module, compare closure over `compounding_convention.rs`, `compounding_factor.rs`, `compounding_frequency.rs`, `compounding_schedule.rs`, `compounding_validation.rs`, `continuous_compounding.rs`, `discrete_compounding.rs`, `equivalent_compounding.rs`, `irregular_compounding.rs`, `variable_compounding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
