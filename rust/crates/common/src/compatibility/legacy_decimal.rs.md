# compatibility/legacy_decimal.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Null is zero only where the caller says that these records meant it so | `null_is_zero_only_where_the_caller_says_so` |
| Whole numbers keep every digit, and a number printed from a float is marked | `whole_numbers_keep_every_digit_and_a_float_is_marked` |

<!-- Common legacy decimal contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/compatibility/legacy_decimal.rs` responsibility in the Common design. Read supported decimal legacy form without lossy floating conversion; keep canonical output separate from raw-format preservation. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Read supported decimal legacy form without lossy floating conversion; keep canonical output separate from raw-format preservation. Validate applicable `EncodingRevision, Presence, InputKind, ExactnessContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Legacy compatible payload and declared format
   ↓
Common legacy decimal contract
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

**Proposed; NotRun.** **Compatibility / NotRun.** Preserve old decoder behavior for legacy null and division-by-zero fixtures. For the qualified path distinguish Null, explicit zero and DivisionByZero, and fail a lossy conversion when caller required exactness. Verify the legacy decimal result tracks its own scoped evidence; an unavailable owner result stays unresolved.
