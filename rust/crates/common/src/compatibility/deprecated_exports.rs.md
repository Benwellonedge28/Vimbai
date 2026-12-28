# compatibility/deprecated_exports.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A list of the older names and what takes their place. The older ones stay until every user has moved.

| Rule | Where it is tested |
| --- | --- |
| Both the old and the new names exist | `both_the_old_and_the_new_names_exist` |
| `REMOVED` lists the names that worked in binary fractions and are gone since 2026-12-27, each with a name that exists | `both_the_old_and_the_new_names_exist` |
| The older names stay as short forms, as section 43.1 of the design says, and give the answer their successors give | `a_short_form_gives_the_answer_of_its_successor` |

<!-- Common deprecated exports contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/compatibility/deprecated_exports.rs` responsibility in the Common design. Preserve public names via re-exports until scoped parity and an approved deprecation window; do not compile two implementations with separate behavior. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Preserve public names via re-exports until scoped parity and an approved deprecation window; do not compile two implementations with separate behavior. Validate applicable `EncodingRevision, Presence, InputKind, ExactnessContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Legacy compatible payload and declared format
   ↓
Common deprecated exports contract
   ↓
Versioned compatibility projection
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `InvalidPayload, LossyConversion or UnmappedAlias` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `EncodingRevision, Presence, InputKind, ExactnessContext` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Compatibility / NotRun.** Preserve old decoder behavior for legacy null and division-by-zero fixtures. For the qualified path distinguish Null, explicit zero and DivisionByZero, and fail a lossy conversion when caller required exactness. Verify the deprecated exports result tracks its own scoped evidence; an unavailable owner result stays unresolved.
