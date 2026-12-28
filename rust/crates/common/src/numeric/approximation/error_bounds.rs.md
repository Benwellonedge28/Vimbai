# numeric/approximation/error_bounds.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| An answer is rounded, and so can become an amount, only when both ends round to the same value | `it_is_rounded_only_when_both_ends_agree` |
| Ends the wrong way round are refused, and an unclear sign is said to be unclear | `ends_the_wrong_way_round_are_refused_and_an_unclear_sign_is_said_to_be` |
| Adding, subtracting, multiplying and squaring ranges gives a range with every answer in it | `a_range_holds_every_answer` |
| A fraction is exact when it fits in the digits asked for; otherwise its ends go outward | `a_fraction_is_exact_when_it_fits_and_goes_outward_when_not` |

<!-- Common error bounds contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/approximation/error_bounds.rs` responsibility in the Common design. Carry admitted approximation interval with units and open/closed boundaries; a sample estimate is not proof of exact value. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Carry admitted approximation interval with units and open/closed boundaries; a sample estimate is not proof of exact value. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common error bounds contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the error bounds result tracks its own scoped evidence; an unavailable owner result stays unresolved.
