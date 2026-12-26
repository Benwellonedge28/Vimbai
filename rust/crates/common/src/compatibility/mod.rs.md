# compatibility/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reading what older versions wrote. Nothing uses it yet.

# Ownership

This file owns the planned `src/compatibility/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Expose versioned adapters to Common semantics, not a shadow implementation of finance or temporal rules.

No Rust implementation exists at the planned path at the baseline.

[money.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/money.rs) wraps BigDecimal; the compatibility decoder accepts decimal strings and JSON numbers and maps JSON null to zero. Its legacy division returns zero for a zero divisor and otherwise rounds to scale 34, and its legacy allocation maps negative weights to zero and splits evenly when the effective weight total is zero. Preserve existing behavior at explicit legacy entry points, not as qualified defaults.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 403; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Expose versioned adapters to Common semantics, not a shadow implementation of finance or temporal rules. Validate applicable `EncodingRevision, Presence, InputKind, ExactnessContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Compatibility facade reports recognized versions and unresolved migrations separately. Explicit child contracts: `deprecated_exports.rs`, `legacy_decimal.rs`, `legacy_decimal_text.rs` (in place of `legacy_float.rs`), `legacy_identifier.rs`, `legacy_payload.rs`, `legacy_rounding.rs`, `legacy_timestamp.rs`.

# Integration

```text
Legacy compatible payload and declared format
   ↓
Common compatibility/mod
   ↓
Versioned compatibility projection
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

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

File-specific acceptance (NotRun): Supply supported version and unsupported version record; return distinct compatibility outcomes without source rewriting.

Run [CM111-02](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-02) with focused positive/negative cases on the file rule: Expose versioned adapters to Common semantics, not a shadow implementation of finance or temporal rules. Validate invariance on readback and compatibility. New behavior remains NotRun.
