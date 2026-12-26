# numeric/decimal/canonical.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The one way to write a decimal where two copies must match exactly, as when a record is hashed. It is named `common.decimal_text`, edition 1.

| Rule | Where it is tested |
| --- | --- |
| Equal values are written alike, with every digit and no exponent | `equal_values_are_written_alike` |
| Another name or edition is refused | `another_edition_or_format_is_refused` |
| Zeros past the budget are not written | `zeros_past_the_budget_are_not_written` |

The accounts store amounts with six decimal places and hash them as stored. That has not changed.

<!-- Common canonical contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/numeric/decimal/canonical.rs` responsibility in the Common design. Define stable representation of sign, coefficient and scale with canonical zero; retain original display scale separately when required. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Define stable representation of sign, coefficient and scale with canonical zero; retain original display scale separately when required. Validate applicable `ExactDecimal, NumericContext, ResultClass, RoundingMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact scalar inputs and requested precision
   ↓
Common canonical contract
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

**Proposed; NotRun.** **Numeric / NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float. Verify the canonical result tracks its own scoped evidence; an unavailable owner result stays unresolved.
