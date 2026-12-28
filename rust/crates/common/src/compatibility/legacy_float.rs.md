> **Do not create this Rust file.** The owner's decimal-only rule of 2026-12-09 forbids a float adapter. `legacy_decimal_text.rs` does this
> job from the original text ([specification](legacy_decimal_text.rs.md)). Reason: [COMMON-DESIGN.md](../../COMMON-DESIGN.md), "How the two
> halves fit together". The rest of this page is kept as history.

<!-- Common legacy float contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/compatibility/legacy_float.rs` responsibility in the Common design. Accept only finite legacy binary input through an explicit lossy boundary; decimal projection cannot reconstruct a missing original source amount. No Rust implementation exists at the planned path at the baseline. money.rs wraps BigDecimal; the compatibility decoder accepts decimal strings and JSON numbers and maps JSON null to zero. Its legacy division returns zero for a zero divisor and otherwise rounds to scale 34, and its legacy allocation maps negative weights to zero and splits evenly when the effective weight total is zero. Preserve existing behavior at explicit legacy entry points, not as qualified defaults.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Accept only finite legacy binary input through an explicit lossy boundary; decimal projection cannot reconstruct a missing original source amount. Validate applicable `EncodingRevision, Presence, InputKind, ExactnessContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Legacy compatible payload and declared format
   ↓
Common legacy float contract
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

**Proposed; NotRun.** **Compatibility / NotRun.** Preserve old decoder behavior for legacy null and division-by-zero fixtures. For the qualified path distinguish Null, explicit zero and DivisionByZero, and fail a lossy conversion when caller required exactness. Verify the legacy float result tracks its own scoped evidence; an unavailable owner result stays unresolved.
