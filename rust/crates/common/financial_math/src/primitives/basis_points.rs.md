<!-- Financial_Math basis points contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the basis points contract in Financial Math `primitives`. Planned Rust target: `src/primitives/basis_points.rs`. See pinned Financial Math design at source line 394. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Convert exactly to dimensionless rate as value divided by 10,000, no percent-scale ambiguity. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Common exact amounts and typed numeric inputs
   ↓
Financial_Math basis points contract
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

**Proposed; NotRun.** **Exact operands and time conventions (NotRun).** 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. Verify the basis points result tracks its own scoped evidence; an unavailable owner result stays unresolved.
