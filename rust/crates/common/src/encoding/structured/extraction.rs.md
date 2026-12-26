# encoding/structured/extraction.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| JSON with a field given twice is refused, however deep it is | `a_field_given_twice_is_refused_however_deep_it_is` |
| Broken, very deep and oversized JSON is refused | `broken_deep_and_oversized_json_is_refused` |
| A number keeps every digit or is refused. One with a point has to be sent as text | `a_number_keeps_every_digit_or_is_refused` |
| A value of another kind is an error that names its field | `a_value_of_another_kind_is_an_error_at_its_field` |

<!-- Common extraction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/encoding/structured/extraction.rs` responsibility in the Common design. Read a named typed value with separate Missing, Null, Invalid and Present outcomes, never default text parse failure to zero. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Read a named typed value with separate Missing, Null, Invalid and Present outcomes, never default text parse failure to zero. Validate applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Admitted text, decimal or byte value
   ↓
Common extraction contract
   ↓
Exact value or canonical representation
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `MalformedInput, LossyTarget or AmbiguousForm` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Encoding / NotRun.** Round-trip exact decimal text 9007199254740993.0100001, original bytes with leading zeros, explicit Null and absent field. Never let an intermediate float or zero default change values. Verify the extraction result tracks its own scoped evidence; an unavailable owner result stays unresolved.
