# primitives/identifiers/generation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Makes a version 4 UUID from random bytes that the program supplies, or a key that the same content always has.

| Rule | Where it is tested |
| --- | --- |
| The key is the bytes given, with the version marked | `a_key_is_the_bytes_given_with_the_version_marked` |
| No randomness means no key. There is no fallback to a clock or a counter | `no_randomness_means_no_key` |
| The operating system gives other numbers each time | `the_operating_system_never_gives_the_same_numbers_twice` |
| The same content has one key in each place, on every device | `the_same_content_has_one_key_in_each_place` |

`SystemRandom` asks the operating system, through the library `getrandom`, which the owner approved on 2026-12-27. `service_id` in `src/ids.rs` uses it.

<!-- Common generation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/primitives/identifiers/generation.rs` responsibility in the Common design. Consume an approved identifier source with explicit collision contract, while permitting deterministic injected sources for fixtures. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Consume an approved identifier source with explicit collision contract, while permitting deterministic injected sources for fixtures. Validate applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Declared typed key, range or sequence context
   ↓
Common generation contract
   ↓
Qualified primitive or typed refusal
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `ScopeMismatch, SequenceExhausted or InvalidRange` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Primitives / NotRun.** Equal text in different namespaces is not the same ID. Compare [1,2) and [2,3) with zero overlap; exhausting a fixed sequence refuses instead of wrapping. Verify the generation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
