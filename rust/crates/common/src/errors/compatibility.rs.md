# errors/compatibility.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Failure | Meaning |
| --- | --- |
| `UnknownEdition`, `UnknownFormat`, `UnknownCode` | A version, older format or failure code this program does not know |
| `UnsupportedCapability` | The operation is not offered |
| `CurrencyMismatch`, `TypeMismatch` | Two values that do not go together |

Its codes are tested with all other families in [mod.rs](mod.rs.md). Reading older formats comes with `src/compatibility`.

# Ownership

This file owns the planned `src/errors/compatibility.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Return unsupported older input or known lossy equivalence separately and preserve safe source-format references.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 243; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Return unsupported older input or known lossy equivalence separately and preserve safe source-format references. Validate applicable `ErrorKind, FieldRef, ValueClass, ExpectedConstraint` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Incompatible schema and unknown optional field must remain separate outcomes.

# Integration

```text
Observed typed validation or operation failure
   ↓
Common errors/compatibility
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

File-specific acceptance (NotRun): Decode version major 2 using supported major 1 and an optional unknown field in version 1; first fails explicitly, second follows documented compatibility.

Run [CM111-05](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-05) with focused positive/negative cases on the file rule: Return unsupported older input or known lossy equivalence separately and preserve safe source-format references. Validate invariance on readback and compatibility. New behavior remains NotRun.
