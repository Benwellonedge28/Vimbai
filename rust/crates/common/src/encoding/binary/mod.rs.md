# encoding/binary/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `hexadecimal` and `base64`. Their rules and tests are on their own pages.

# Ownership

This file owns the planned `src/encoding/binary/mod.rs` responsibility in the [Common design](../../../COMMON-DESIGN.md). Expose supported byte encodings with explicit variants and decode limits, without treating bytes as UTF-8 text.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../../COMMON-DESIGN.md) at source line 385; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Expose supported byte encodings with explicit variants and decode limits, without treating bytes as UTF-8 text. Validate applicable `TypeTag, EncodingVersion, Presence, CanonicalForm` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Binary encoding facade distinguishes byte presence from empty byte payload. Explicit child contracts: `base64.rs`, `hexadecimal.rs`.

# Integration

```text
Admitted text, decimal or byte value
   ↓
Common encoding/binary/mod
   ↓
Exact value or canonical representation
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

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

File-specific acceptance (NotRun): Round-trip absent payload and present zero-length payload through explicit field tags; assert distinct outputs.

Run [CM111-04](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-04) with focused positive/negative cases on the file rule: Expose supported byte encodings with explicit variants and decode limits, without treating bytes as UTF-8 text. Validate invariance on readback and compatibility. New behavior remains NotRun.
