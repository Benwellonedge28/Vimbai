# monetary/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Amounts of money with their currency: adding, comparing, dividing, rounding and sharing out. `Money` stays the only money type.

Nothing in the program uses these files yet. Users move over in step 6 of the build order in `COMMON-DESIGN.md`.

# Ownership

This file owns the planned `src/monetary/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Supply exact money representations and primitive algebra without determining eligibility, fees, tax, FX source or posting.

No Rust implementation exists at the planned path at the baseline.

[money.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/money.rs) wraps BigDecimal; the compatibility decoder accepts decimal strings and JSON numbers and maps JSON null to zero. Its legacy division returns zero for a zero divisor and otherwise rounds to scale 34, and its legacy allocation maps negative weights to zero and splits evenly when the effective weight total is zero. Preserve existing behavior at explicit legacy entry points, not as qualified defaults.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 310; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Supply exact money representations and primitive algebra without determining eligibility, fees, tax, FX source or posting. Validate applicable `Money, CurrencyId, RoundingContext, WeightIdentity, Residual` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Monetary facade retains exact primitive amounts while distinguishing explicit rounding and currency context. Explicit child contracts: `allocation/mod.rs`, `arithmetic/mod.rs`, `conversion/mod.rs`, `representation/mod.rs`, `validation/mod.rs`.

# Integration

```text
Exact amounts, unit IDs and caller-supplied policy
   ↓
Common monetary/mod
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

File-specific acceptance (NotRun): An exact amount and quantized view share context label but disparate precision; retain both and their explicit result roles.

Run [CM111-07](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-07) with focused positive/negative cases on the file rule: Supply exact money representations and primitive algebra without determining eligibility, fees, tax, FX source or posting. Validate invariance on readback and compatibility. New behavior remains NotRun.
