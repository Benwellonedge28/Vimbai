# numeric/fractions/rational.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An exact fraction, so that a third stays a third until somebody chooses how to round it.

| Rule | Where it is tested |
| --- | --- |
| A value has one form: lowest terms, with any minus sign on top | `a_value_has_one_form` |
| Nothing below the line is an error | `nothing_over_two_is_nothing_and_nothing_over_nothing_is_an_error` |
| A third three times is one | `a_third_three_times_is_one` |
| A decimal survives becoming a fraction and back | `a_decimal_survives_becoming_a_fraction_and_back` |
| A fraction past the budget is refused | `a_fraction_past_the_budget_is_refused` |

<!-- Common rational contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/fractions/rational.rs` responsibility in the Common design. Normalize denominator sign and finite reduced representation with bounded work; divide by zero fails. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Normalize denominator sign and finite reduced representation with bounded work; divide by zero fails. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common rational contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the rational result tracks its own scoped evidence; an unavailable owner result stays unresolved.
