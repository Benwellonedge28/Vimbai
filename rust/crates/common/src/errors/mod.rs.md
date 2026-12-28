# errors/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Seven families of failure, one file each. `CommonError` is any of them, and `Located` adds the name of the field.

| Rule | Where it is tested |
| --- | --- |
| Every failure has its own fixed code. An unknown code is refused, not matched to a similar one | `every_code_is_different_and_reads_back_as_itself` |
| A malformed amount, an amount that does not fit and a spent budget are three kinds of failure | `a_bad_amount_a_bad_scale_and_a_spent_budget_stay_apart` |
| The field and the original cause survive being written as JSON and read back | `a_located_failure_keeps_its_field_and_its_cause_when_written_and_read` |
| A failure never repeats the value that failed. A field name is letters, digits, `_`, `.`, `[` and `]`, at most 128 characters | `what_a_person_typed_cannot_pass_as_a_field_name` |

Decided while building:

- `NumericError` in the interface list is not a type of its own. A numeric function that can fail in more than one way returns `CommonError`.
- `BudgetExceeded` is not repeated under arithmetic. Running out is always a `ResourceError`, so there is one name for it.
- `MoneyError` in `src/money.rs` keeps its shape for its present users. New code uses the types here.
- The text of a failure is English for developers. Text shown to people is translated elsewhere, from the code.

# Ownership

This file owns the planned `src/errors/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Expose stable typed Common failures; no authorization policy or component-specific transport responses.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 236; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Expose stable typed Common failures; no authorization policy or component-specific transport responses. Validate applicable `ErrorKind, FieldRef, ValueClass, ExpectedConstraint` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: The typed failure facade must preserve exact category and bounded field reference from each child contract. Explicit child contracts: `arithmetic.rs`, `compatibility.rs`, `conversion.rs`, `representation.rs`, `resource.rs`, `temporal.rs`, `validation.rs`.

# Integration

```text
Observed typed validation or operation failure
   ↓
Common errors/mod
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

File-specific acceptance (NotRun): Two synthetic failures differ only in resource versus malformed representation category; compare serialized categories and correct field references.

Run [CM111-05](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-05) with focused positive/negative cases on the file rule: Expose stable typed Common failures; no authorization policy or component-specific transport responses. Validate invariance on readback and compatibility. New behavior remains NotRun.
