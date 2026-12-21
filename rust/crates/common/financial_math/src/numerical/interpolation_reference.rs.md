<!-- Financial_Math interpolation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interpolation reference contract in Financial Math `numerical`. Planned Rust target: `src/numerical/interpolation_reference.rs`. See pinned Financial Math design at source line 839. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Invoke approved financial curve method on qualified point range with explicit extrapolation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Pure financial operands and approved numeric backends
   ↓
Financial_Math interpolation reference contract
   ↓
Checked numerical results
~~~

# Scalability

No semantic limit is imposed on valid numerical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `operation`, `domain`, `method_rev`, `working_precision`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Exact operands and time conventions (NotRun).** 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. Verify the interpolation reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
