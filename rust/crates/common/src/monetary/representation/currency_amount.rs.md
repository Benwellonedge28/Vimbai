# monetary/representation/currency_amount.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An amount and the name of its currency. The name is not looked up here; that belongs to Currency.

| Rule | Where it is tested |
| --- | --- |
| Amounts in two currencies are never equal, and a missing currency is an error | `five_dollars_are_not_five_rand_and_a_currency_is_never_assumed` |
| It is sent as text with every digit. A JSON number is refused | `it_travels_as_text_with_every_digit` |

<!-- Common currency amount contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/monetary/representation/currency_amount.rs` responsibility in the Common design. Pair typed currency identity and exact amount; unknown currency is not a local default. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Pair typed currency identity and exact amount; unknown currency is not a local default. Validate applicable `Money, CurrencyId, RoundingContext, WeightIdentity, Residual` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact amounts, unit IDs and caller-supplied policy
   ↓
Common currency amount contract
   ↓
Exact or explicitly quantized amount result
~~~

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

**Proposed; NotRun.** **Monetary / NotRun.** USD 10 with weights [1,1,1] at increment 0.01 and declared first-position residual gives 3.34, 3.33, 3.33. Preserve exact total and decline EUR/USD addition. Unknown weight is not zero weight. Verify the currency amount result tracks its own scoped evidence; an unavailable owner result stays unresolved.
