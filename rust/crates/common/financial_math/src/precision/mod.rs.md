<!-- Src Precision module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named precision module interfaces, including `approximation.rs`, `cash_rounding.rs`, `currency_rounding.rs`, `decimal_context.rs`, `error_bound.rs`, `exactness_status.rs`, `output_precision.rs`, `precision_policy.rs`, `precision_validation.rs`, `rounding_boundary.rs`, `rounding_policy.rs`, `rounding_residual.rs`, `significant_digits.rs`, `working_precision.rs`. The pinned owner design declares `src/precision/mod.rs` at line 415.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `approximation`, `cash_rounding`, `currency_rounding`, `decimal_context`, `error_bound`, `exactness_status`, `output_precision`, `precision_policy`, `precision_validation`, `rounding_boundary`, `rounding_policy`, `rounding_residual`, `significant_digits`, `working_precision`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Expose each previously verified child interface only in its declared role: `approximation.rs`, `cash_rounding.rs`, `currency_rounding.rs`, `decimal_context.rs`, `error_bound.rs`, `exactness_status.rs`, `output_precision.rs`, `precision_policy.rs`, `precision_validation.rs`, `rounding_boundary.rs`, `rounding_policy.rs`, `rounding_residual.rs`, `significant_digits.rs`, `working_precision.rs`. Importing the group dispatches no work.

# Integration

~~~text
Owner numeric policy and qualified result
   ↓
Src Precision module boundary
   ↓
Exactness and rounding budget
~~~

# Scalability

No semantic limit is imposed on valid precision records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `precision_policy`, `scale`, `rounding_mode`, `bound`, `residual`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact operands and time conventions (NotRun). 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. In a synthetic composition fixture, import each previously qualified child (`approximation.rs`, `cash_rounding.rs`, `currency_rounding.rs`, `decimal_context.rs`, `error_bound.rs`, `exactness_status.rs`, `output_precision.rs`, `precision_policy.rs`, `precision_validation.rs`, `rounding_boundary.rs`, `rounding_policy.rs`, `rounding_residual.rs`, `significant_digits.rs`, `working_precision.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
