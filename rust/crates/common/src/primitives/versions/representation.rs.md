# primitives/versions/representation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A version is counted (3), dotted (1.4.2) or a label (a commit). It always says what it is a version of.

| Rule | Where it is tested |
| --- | --- |
| A dotted version is written one way only, in whole numbers | `a_dotted_version_is_read_one_way_only` |
| One read from a file is checked | `a_version_in_a_file_is_checked_when_it_is_read` |

<!-- Common representation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/primitives/versions/representation.rs` responsibility in the Common design. Preserve scheme, exact tokens and optional lineage with no consumer-specific ordering rule. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Preserve scheme, exact tokens and optional lineage with no consumer-specific ordering rule. Validate applicable `Namespace, TypedId, Version, BoundKind, SequenceToken` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Declared typed key, range or sequence context
   ↓
Common representation contract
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

**Proposed; NotRun.** **Primitives / NotRun.** Equal text in different namespaces is not the same ID. Compare [1,2) and [2,3) with zero overlap; exhausting a fixed sequence refuses instead of wrapping. Verify the representation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
