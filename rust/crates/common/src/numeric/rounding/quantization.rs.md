# numeric/rounding/quantization.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Rounds a value to a step, to a number of places, or to a number of significant digits. The answer carries what was left out, so a rounding is
never silent.

| Rule | Where it is tested |
| --- | --- |
| Each mode treats ties and negative numbers as its name says | `each_mode_treats_ties_and_signs_as_its_name_says` |
| The rounded value and what was left out make the original | `the_rounded_value_and_what_is_left_make_the_original` |
| A value already on the step stays exact in every mode | `a_value_already_on_the_step_is_left_exact_by_every_mode` |
| A step can be any amount, such as 0.05 | `steps_need_not_be_powers_of_ten` |
| A step of nothing or less is refused | `a_step_of_nothing_or_less_is_refused` |
| Long values that differ in the last digit stay different | `two_long_values_that_differ_in_the_last_digit_stay_different` |
| Significant digits are counted from the first that is not zero | `significant_digits_are_counted_from_the_first_that_is_not_zero` |
| An impossible number of places is refused before it is built | `an_impossible_number_of_places_is_refused_before_it_is_built` |

<!-- Common quantization contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/rounding/quantization.rs` responsibility in the Common design. Use admitted quantization increment and mode with exact intermediates; return signed residual and checked output. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Use admitted quantization increment and mode with exact intermediates; return signed residual and checked output. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common quantization contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the quantization result tracks its own scoped evidence; an unavailable owner result stays unresolved.
