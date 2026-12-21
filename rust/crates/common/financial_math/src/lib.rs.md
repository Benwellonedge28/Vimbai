# Ownership

This file owns the lib contract in Financial Math `src`. Planned Rust target: `src/lib.rs`. See pinned [Financial Math design](../FINANCIAL-MATH-DESIGN.md) at pinned source line 371. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only.

# Invariants

Expose safe consumer-independent mathematical ports without I/O, policy ownership, posting or instrument operations. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

The public façade passes explicit precision, period basis, and currency information to the owning mathematical operation. It must not choose a default from caller identity, process locale, clock, or deployment configuration.

# Integration

```text
Qualified purely numerical requests
   ↓
lib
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

File-specific proposed acceptance (NotRun): From two independent caller adapters, submit the same exact USD values and explicit period/rounding settings and assert identical calculation and provenance across both. Remove the required period setting in one request and expect the same missing-input failure as a direct call, with no default or mutation.

Shared acceptance context: See [D143-A](../FINANCIAL-MATH-ACCEPTANCE-143.md#d143-a) (NotRun). Change only unit, day convention or precision and assert a typed failure, not silently normalized output. Include one explicit violation of the file-level invariant and compare scoped outcomes.
