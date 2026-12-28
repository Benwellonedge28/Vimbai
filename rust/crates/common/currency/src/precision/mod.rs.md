# precision/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `minor_units`. It holds no logic.

<!-- Src Precision module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named precision module interfaces, including `cash_increment.rs`, `decimal_scale.rs`, `display_precision.rs`, `minor_units.rs`, `non_decimal.rs`, `precision_history.rs`, `precision_status.rs`, `rounding_metadata.rs`, `settlement_precision.rs`, `subdivision.rs`. The pinned owner design declares `src/precision/mod.rs` at line 356.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. Expose only the applicable mapped interfaces: `cash_increment.rs`, `decimal_scale.rs`, `display_precision.rs`, `minor_units.rs`, `non_decimal.rs`, `precision_history.rs`, `precision_status.rs`, `rounding_metadata.rs`, `settlement_precision.rs`, `subdivision.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `cash_increment.rs`, `decimal_scale.rs`, `display_precision.rs`, `minor_units.rs`, `non_decimal.rs`, `precision_history.rs`, `precision_status.rs`, `rounding_metadata.rs`, `settlement_precision.rs`, `subdivision.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Src Precision module boundary
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible precision module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. In a synthetic composition fixture, import each previously qualified child (`cash_increment.rs`, `decimal_scale.rs`, `display_precision.rs`, `minor_units.rs`, `non_decimal.rs`, `precision_history.rs`, `precision_status.rs`, `rounding_metadata.rs`, `settlement_precision.rs`, `subdivision.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
