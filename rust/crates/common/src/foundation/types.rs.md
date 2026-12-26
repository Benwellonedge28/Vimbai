# foundation/types.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A value is accepted only as the kind it is. A plain decimal is not money | `a_plain_number_is_not_accepted_as_money` |
| A `Name` is lower-case words joined by dots, at most 128 characters | `a_name_is_lower_case_words_joined_by_dots` |
| A description with an unknown field is refused | `a_description_with_a_field_nobody_knows_is_refused` |

There is no general "wrap any number" type, because it could be used to get round the checks on `Money`.

<!-- Common types contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/types.rs` responsibility in the Common design. Publish typed primitives as one shared vocabulary, avoiding duplicate decimal or date implementations in consumer packages. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Publish typed primitives as one shared vocabulary, avoiding duplicate decimal or date implementations in consumer packages. Validate applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Approved typed semantics and context
   ↓
Common types contract
   ↓
Common value contracts for any consumer
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `UnsupportedSemanticVersion or IncompatibleType` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Foundation / NotRun.** Two caller roles request identical admitted primitive input and context. Their output and error must be identical; role-specific policy belongs outside Common. Verify the types result tracks its own scoped evidence; an unavailable owner result stays unresolved.
