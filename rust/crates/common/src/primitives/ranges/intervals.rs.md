# primitives/ranges/intervals.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Ranges placed end to end count nothing twice | `two_ranges_end_to_end_count_nothing_twice` |
| An empty range is an answer; one the wrong way round is an error | `empty_is_an_answer_and_backwards_is_an_error` |
| Two ranges with a gap between them are not joined, even when the gap is one value | `a_gap_is_not_joined_over_even_of_a_single_value` |
| Overlap and join agree with looking at every value, for every pair of ranges over 0 to 3 | `overlap_and_join_agree_with_looking_at_every_value` |

<!-- Common intervals contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/primitives/ranges/intervals.rs` responsibility in the Common design. Construct explicit ranges preserving empty versus invalid and preventing boundary double inclusion on joins. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Construct explicit ranges preserving empty versus invalid and preventing boundary double inclusion on joins. Validate applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Declared typed key, range or sequence context
   ↓
Common intervals contract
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

**Proposed; NotRun.** **Primitives / NotRun.** Equal text in different namespaces is not the same ID. Compare [1,2) and [2,3) with zero overlap; exhausting a fixed sequence refuses instead of wrapping. Verify the intervals result tracks its own scoped evidence; an unavailable owner result stays unresolved.
