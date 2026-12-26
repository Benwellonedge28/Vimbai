# errors/temporal.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Failure | Meaning |
| --- | --- |
| `InvalidDate`, `InvalidTime`, `InvalidOffset` | No such date, time of day or offset |
| `InvalidInterval` | The end is before the start |
| `OutOfRange` | Outside the dates that can be held |
| `Ambiguous` | The clocks went back, so the local time happened twice |
| `Nonexistent` | The clocks went forward, so the local time never happened |
| `ClockUnavailable` | The clock could not be read |

Its codes are tested with all other families in [mod.rs](mod.rs.md). The checks that raise them come with `src/temporal`.

# Ownership

This file owns the planned `src/errors/temporal.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Distinguish nonexistent date, ambiguous offset, invalid interval and unsupported temporal range.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 241; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Distinguish nonexistent date, ambiguous offset, invalid interval and unsupported temporal range. Validate applicable `ErrorKind, FieldRef, ValueClass, ExpectedConstraint` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Ambiguous civil time and nonexistent civil time must have distinct typed diagnostics.

# Integration

```text
Observed typed validation or operation failure
   ↓
Common errors/temporal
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

File-specific acceptance (NotRun): Use artificial calendar transition fixtures containing overlap and gap; assert ambiguity and nonexistence respectively.

Run [CM111-05](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-05) with focused positive/negative cases on the file rule: Distinguish nonexistent date, ambiguous offset, invalid interval and unsupported temporal range. Validate invariance on readback and compatibility. New behavior remains NotRun.
