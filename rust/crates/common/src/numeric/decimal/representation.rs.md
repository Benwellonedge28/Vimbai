# numeric/decimal/representation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Decimal` is an exact decimal number: its digits and how many of them are decimal places. `Money` holds the same kind of number, so an amount
crosses between them unchanged.

| Rule | Where it is tested |
| --- | --- |
| 1.5 and 1.50 are equal, and each keeps the places it was given | `the_same_value_at_another_scale_is_equal_and_keeps_its_places` |
| An amount goes in and comes out unchanged, however long | `an_amount_goes_in_and_comes_out_unchanged_however_long` |

<!-- Common representation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/decimal/representation.rs` responsibility in the Common design. Represent signed arbitrary-precision decimal value independent of destination's fixed wire scale. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Represent signed arbitrary-precision decimal value independent of destination's fixed wire scale. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common representation contract
   ↓
Exact, rounded or unrepresentable typed result
~~~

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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the representation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
