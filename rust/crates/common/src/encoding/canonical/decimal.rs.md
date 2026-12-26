# encoding/canonical/decimal.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The written form itself is defined in `numeric/decimal/canonical.rs`. This file reads it strictly.

| Rule | Where it is tested |
| --- | --- |
| Only the one form is read: `1.50` is refused | `only_the_one_form_is_read` |
| The places a number was stated with can be kept beside it | `the_places_a_number_was_stated_with_are_kept_beside_it` |

<!-- Common decimal contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/encoding/canonical/decimal.rs` responsibility in the Common design. Define canonical plain decimal output independently of UI formatting. Preserve requested scale metadata separately when business evidence requires it. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Define canonical plain decimal output independently of UI formatting. Preserve requested scale metadata separately when business evidence requires it. Validate applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Admitted text, decimal or byte value
   ↓
Common decimal contract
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

**Proposed; NotRun.** **Encoding / NotRun.** Round-trip exact decimal text 9007199254740993.0100001, original bytes with leading zeros, explicit Null and absent field. Never let an intermediate float or zero default change values. Verify the decimal result tracks its own scoped evidence; an unavailable owner result stays unresolved.
