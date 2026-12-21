# Ownership

This file owns the error contract in Financial Math `src`. Planned Rust target: `src/error.rs`. See pinned [Financial Math design](../FINANCIAL-MATH-DESIGN.md) at pinned source line 372. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only.

# Invariants

Return typed numeric and evidence failures, never a fabricated zero result. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

Map precision refusal, incompatible units, and absent valuation basis to distinct stable error categories. Retain a safe field locator and the requested convention without emitting a monetary result or exposing raw caller payloads.

# Integration

```text
Qualified purely numerical requests
   ↓
error
   ↓
Financial Math public APIs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `method_rev`, `precision_policy`, `evidence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Divide an exact zero USD cash flow by a positive dimensionless factor and expect a qualified USD0. Request a division by zero with the same amount and expect a typed undefined result, not USD0. Change only basis coverage to missing and expect the separate evidence category.

Shared acceptance context: See [D143-A](../FINANCIAL-MATH-ACCEPTANCE-143.md#d143-a) (NotRun). Change only unit, day convention or precision and assert a typed failure, not silently normalized output. Include one explicit violation of the file-level invariant and compare scoped outcomes.
