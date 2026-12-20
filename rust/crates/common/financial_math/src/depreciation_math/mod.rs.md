<!-- Src Depreciation Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `declining_balance_arithmetic.rs`, `depreciation_math_validation.rs`, `residual_floor.rs`, `straight_line_arithmetic.rs`, `sum_of_years_digits_arithmetic.rs`, `units_of_production_arithmetic.rs`. The pinned owner design declares `src/depreciation_math/mod.rs` at line 798.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `declining_balance_arithmetic`, `depreciation_math_validation`, `residual_floor`, `straight_line_arithmetic`, `sum_of_years_digits_arithmetic`, `units_of_production_arithmetic`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `declining_balance_arithmetic.rs`, `depreciation_math_validation.rs`, `residual_floor.rs`, `straight_line_arithmetic.rs`, `sum_of_years_digits_arithmetic.rs`, `units_of_production_arithmetic.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved inputs and numeric assumptions
   ↓
Src Depreciation Math interface composition
   ↓
Depreciation mathematical components
~~~

# Scalability

No semantic limit is imposed on valid depreciation math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by explicit owner rounding policy and stable per-line key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact compatible allocations; show residual and do not hide insufficient inputs.

# Errors

Use typed IneligibleWeight / IncompatibleUnit / Infeasible / ResidualUnallocated outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cost`, `residual`, `useful_events`, `rate_basis`, `amount`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Allocation and rounding conservation (NotRun). Distribute USD100.00 by explicit equal weights over IDs A, B and C at cent precision. With chosen largest remainder and stable A-first tie-break, outputs USD33.34, USD33.33 and USD33.33 sum to exactly USD100.00. Changing input order cannot change tie result. Keep no-coverage weights typed missing and no silent equal allocation for unsupported drivers. For this module, compare closure over `declining_balance_arithmetic.rs`, `depreciation_math_validation.rs`, `residual_floor.rs`, `straight_line_arithmetic.rs`, `sum_of_years_digits_arithmetic.rs`, `units_of_production_arithmetic.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
