# errors/validation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Failure | Meaning |
| --- | --- |
| `Missing`, `Null` | Absent, or present and null. Neither is zero |
| `Malformed`, `OutOfRange`, `Conflict`, `Ambiguous` | Badly written, outside the range, contradicting another value, or open to two readings |
| `Failed` | A condition was checked and does not hold |
| `Unverified` | A condition could not be checked. That is not a yes |

The last two are tested in [invariants.rs](../foundation/invariants.rs.md); all codes in [mod.rs](mod.rs.md).

# Ownership

This file owns the planned `src/errors/validation.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Identify missing, null, malformed, semantically invalid and unsupported evidence without embedding confidential input.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 238; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Identify missing, null, malformed, semantically invalid and unsupported evidence without embedding confidential input. Validate applicable `ErrorKind, FieldRef, ValueClass, ExpectedConstraint` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Validation identifies the field and reason without mutating the original candidate.

# Integration

```text
Observed typed validation or operation failure
   ↓
Common errors/validation
   ↓
Safe typed failure
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `ResourceExceeded or ClassifiedValue` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `ErrorKind, FieldRef, ValueClass, ExpectedConstraint` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific acceptance (NotRun): Two synthetic values fail different field rules; preserve input record and both field-specific diagnostics.

Run [CM111-05](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-05) with focused positive/negative cases on the file rule: Identify missing, null, malformed, semantically invalid and unsupported evidence without embedding confidential input. Validate invariance on readback and compatibility. New behavior remains NotRun.
