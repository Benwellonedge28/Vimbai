# encoding/canonical/ordering.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Also writes the bytes of a whole record, for making a digest.

| Rule | Where it is tested |
| --- | --- |
| The order the fields came in does not matter | `the_order_the_fields_came_in_does_not_matter` |
| A field given twice is refused, even with the same value | `a_field_given_twice_is_refused_even_with_the_same_value` |
| Absent, null, empty and not listed give different bytes | `absent_null_empty_and_not_there_at_all_give_different_bytes` |
| A record too large for the budget is refused | `a_record_too_large_for_the_budget_is_refused` |

<!-- Common ordering contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/encoding/canonical/ordering.rs` responsibility in the Common design. Define canonical ordering of admitted keys with explicit comparator and uniqueness; reject duplicate keys before stable encoding. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Define canonical ordering of admitted keys with explicit comparator and uniqueness; reject duplicate keys before stable encoding. Validate applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Admitted text, decimal or byte value
   ↓
Common ordering contract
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

**Proposed; NotRun.** **Encoding / NotRun.** Round-trip exact decimal text 9007199254740993.0100001, original bytes with leading zeros, explicit Null and absent field. Never let an intermediate float or zero default change values. Verify the ordering result tracks its own scoped evidence; an unavailable owner result stays unresolved.
