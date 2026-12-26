# numeric/integer/conversion.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Going from a number of any length to a machine number, and from a decimal to a whole number.

| Rule | Where it is tested |
| --- | --- |
| A number that does not fit is refused, not cut down | `a_number_that_does_not_fit_is_refused_not_cut_down` |
| A decimal with a fraction is not a whole number | `twelve_and_a_half_does_not_become_twelve` |
| A scale below zero is written out only within the budget | `a_scale_below_zero_is_written_out_within_the_budget` |

<!-- Common conversion contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/integer/conversion.rs` responsibility in the Common design. Require exact valid integral representation and destination range; negative-to-unsigned or discarded fraction cannot silently pass. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Require exact valid integral representation and destination range; negative-to-unsigned or discarded fraction cannot silently pass. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common conversion contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the conversion result tracks its own scoped evidence; an unavailable owner result stays unresolved.
