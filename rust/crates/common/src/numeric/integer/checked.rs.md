# numeric/integer/checked.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whole numbers of any length: add, subtract, multiply, divide with remainder, and powers of ten.

| Rule | Where it is tested |
| --- | --- |
| Numbers past the largest machine number carry on; they do not wrap round | `one_more_than_the_largest_machine_number_does_not_wrap_round` |
| Quotient times divisor plus remainder is the number that was divided | `a_division_gives_back_what_it_was_given` |
| A number the budget cannot pay for is refused, never shortened | `a_long_number_past_the_budget_is_refused_and_not_shortened` |
| A power is paid for before it is built | `an_enormous_power_is_refused_before_it_is_built`, `the_cost_of_a_power_covers_what_is_built` |

<!-- Common checked contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/integer/checked.rs` responsibility in the Common design. Use checked integer operations or explicit large integer delegation; no wrap, saturate or panic for ordinary external overflow. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Use checked integer operations or explicit large integer delegation; no wrap, saturate or panic for ordinary external overflow. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common checked contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the checked result tracks its own scoped evidence; an unavailable owner result stays unresolved.
