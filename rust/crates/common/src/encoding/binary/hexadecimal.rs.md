# encoding/binary/hexadecimal.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Every byte comes back, zeros in front stay, and capitals are read only when the caller allows them | `every_byte_comes_back_and_zeros_in_front_stay` |
| Half a byte, a strange letter and too much are refused | `half_a_byte_a_strange_letter_and_too_much_are_refused` |

<!-- Common hexadecimal contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/encoding/binary/hexadecimal.rs` responsibility in the Common design. Validate digit pairs and required casing policy, preserve leading zero bytes and reject odd-length input. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Validate digit pairs and required casing policy, preserve leading zero bytes and reject odd-length input. Validate applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Admitted text, decimal or byte value
   ↓
Common hexadecimal contract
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

**Proposed; NotRun.** **Encoding / NotRun.** Round-trip exact decimal text 9007199254740993.0100001, original bytes with leading zeros, explicit Null and absent field. Never let an intermediate float or zero default change values. Verify the hexadecimal result tracks its own scoped evidence; an unavailable owner result stays unresolved.
