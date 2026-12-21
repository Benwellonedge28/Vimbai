<!-- Src Time Value interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accumulated_value.rs`, `future_value.rs`, `period_solver.rs`, `present_value.rs`, `principal_solver.rs`, `rate_solver.rs`, `time_value_equivalence.rs`, `time_value_result.rs`. The pinned owner design declares `src/time_value/mod.rs` at line 505.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `accumulated_value`, `future_value`, `period_solver`, `present_value`, `principal_solver`, `rate_solver`, `time_value_equivalence`, `time_value_result`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `accumulated_value.rs`, `future_value.rs`, `period_solver.rs`, `present_value.rs`, `principal_solver.rs`, `rate_solver.rs`, `time_value_equivalence.rs`, `time_value_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified cash amount and compatible factors
   ↓
Src Time Value interface composition
   ↓
Financial time value results
~~~

# Scalability

No semantic limit is imposed on valid time value records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `amount_currency`, `period`, `factor`, `precision`, `exactness`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Zero-rate and discounted value (NotRun). A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. For this module, compare closure over `accumulated_value.rs`, `future_value.rs`, `period_solver.rs`, `present_value.rs`, `principal_solver.rs`, `rate_solver.rs`, `time_value_equivalence.rs`, `time_value_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
