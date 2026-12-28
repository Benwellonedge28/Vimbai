# monetary/representation/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `amount`, `currency_amount` and `signed_amount`. Their rules and tests are on their own pages.

# Ownership

This file owns the planned `src/monetary/representation/mod.rs` responsibility in the [Common design](../../../COMMON-DESIGN.md). Expose exact precision-preserving wrappers in a compatibility-safe way without duplicating numerical storage.

No Rust implementation exists at the planned path at the baseline.


Exact planned placement: [pinned master](../../../COMMON-DESIGN.md) at source line 312; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Expose exact precision-preserving wrappers in a compatibility-safe way without duplicating numerical storage. Validate applicable `Money, CurrencyId, RoundingContext, WeightIdentity, Residual` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Money representations preserve currency identity and exact decimal scale independently. Explicit child contracts: `amount.rs`, `currency_amount.rs`, `signed_amount.rs`.

# Integration

```text
Exact amounts, unit IDs and caller-supplied policy
   ↓
Common monetary/representation/mod
   ↓
Exact or explicitly quantized amount result
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `UnitMismatch, DivisionByZero or Unrepresentable` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `Money, CurrencyId, RoundingContext, WeightIdentity, Residual` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific acceptance (NotRun): Round-trip equal numeric magnitudes with differing currency and scale tags; assert explicit tags retained.

Run [CM111-07](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-07) with focused positive/negative cases on the file rule: Expose exact precision-preserving wrappers in a compatibility-safe way without duplicating numerical storage. Validate invariance on readback and compatibility. New behavior remains NotRun.
