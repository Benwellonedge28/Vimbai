<!-- Src Primitives interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `basis_points.rs`, `bounded_value.rs`, `currency_amount.rs`, `factor.rs`, `financial_period.rs`, `monetary_amount.rs`, `optional_value.rs`, `percentage.rs`, `period_fraction.rs`, `rate.rs`, `ratio.rs`, `signed_amount.rs`, `spread.rs`, `weight.rs`. The pinned owner design declares `src/primitives/mod.rs` at line 398.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `basis_points`, `bounded_value`, `currency_amount`, `factor`, `financial_period`, `monetary_amount`, `optional_value`, `percentage`, `period_fraction`, `rate`, `ratio`, `signed_amount`, `spread`, `weight`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `basis_points.rs`, `bounded_value.rs`, `currency_amount.rs`, `factor.rs`, `financial_period.rs`, `monetary_amount.rs`, `optional_value.rs`, `percentage.rs`, `period_fraction.rs`, `rate.rs`, `ratio.rs`, `signed_amount.rs`, `spread.rs`, `weight.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Common exact amounts and typed numeric inputs
   ↓
Src Primitives interface composition
   ↓
Mathematical operand types
~~~

# Scalability

No semantic limit is imposed on valid primitives records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `value`, `unit`, `scale`, `basis`, `precision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact operands and time conventions (NotRun). 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. For this module, compare closure over `basis_points.rs`, `bounded_value.rs`, `currency_amount.rs`, `factor.rs`, `financial_period.rs`, `monetary_amount.rs`, `optional_value.rs`, `percentage.rs`, `period_fraction.rs`, `rate.rs`, `ratio.rs`, `signed_amount.rs`, `spread.rs`, `weight.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
