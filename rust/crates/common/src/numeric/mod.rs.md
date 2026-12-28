# numeric/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Exact numbers of any length: whole numbers, decimals, fractions and percentages, and the rules for rounding them. Nothing here uses a float.
Every operation that can grow takes a work budget and is refused, not shortened, when the budget runs out.

`approximation` is for answers whose digits never end. It gives two decimals with the true answer between them.

Since 2026-12-26 there are also [`differentiation`](differentiation/mod.rs.md) (rates of change), [`linear_algebra`](linear_algebra/mod.rs.md) (tables and
equations) and [`optimisation`](optimisation/mod.rs.md) (the best answer).

# Ownership

This file owns the planned `src/numeric/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Compose exact and explicitly approximate primitives while avoiding accounting formulas, statistical models or business policies.

No Rust implementation exists at the planned path at the baseline.

[money.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/money.rs) wraps BigDecimal; the compatibility decoder accepts decimal strings and JSON numbers and maps JSON null to zero. Its legacy division returns zero for a zero divisor and otherwise rounds to scale 34, and its legacy allocation maps negative weights to zero and splits evenly when the effective weight total is zero. Preserve existing behavior at explicit legacy entry points, not as qualified defaults.


Exact planned placement: [pinned master](../../COMMON-DESIGN.md) at source line 275; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Compose exact and explicitly approximate primitives while avoiding accounting formulas, statistical models or business policies. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Numeric composition separates exact, inexact and resource-limited results. Explicit child contracts: `approximation/mod.rs`, `decimal/mod.rs`, `fractions/mod.rs`, `integer/mod.rs`, `precision/mod.rs`, `rounding/mod.rs`.

# Integration

```text
Exact scalar inputs and requested precision
   ↓
Common numeric/mod
   ↓
Exact, rounded or unrepresentable typed result
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `ArithmeticError, Unrepresentable or BudgetExceeded` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific acceptance (NotRun): Query synthetic exact integer, explicit approximation and budget-exhaustion fixture; assert three distinct outcome classes.

Run [CM111-08](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-08) with focused positive/negative cases on the file rule: Compose exact and explicitly approximate primitives while avoiding accounting formulas, statistical models or business policies. Validate invariance on readback and compatibility. New behavior remains NotRun.
