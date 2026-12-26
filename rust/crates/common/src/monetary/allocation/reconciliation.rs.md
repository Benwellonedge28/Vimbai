# monetary/allocation/reconciliation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Holds `allocate`, which adds the shares up again before it hands them out.

| Rule | Where it is tested |
| --- | --- |
| The shares add up to the amount, and an amount below nothing is shared the same way | `a_hundred_between_three_leaves_no_cent_behind`, `two_hundred_over_twelve_months_comes_back_to_two_hundred` |
| The order of the list does not decide who gets the cent | `the_order_of_the_list_does_not_decide_who_gets_the_cent` |
| A weight of nothing receives nothing | `a_weight_of_nothing_receives_nothing` |
| Part of a cent is reported and given to nobody | `half_a_cent_is_reported_and_not_given_to_anyone` |
| Over 400 made-up splits, no share is a whole step away from its exact share | `many_splits_add_back_and_no_share_is_a_whole_step_out` |
| A very long amount is shared to the cent, or refused for its cost | `a_very_long_amount_is_shared_to_the_cent_or_refused_for_cost` |

<!-- Common reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/monetary/allocation/reconciliation.rs` responsibility in the Common design. Verify exact sum of produced shares equals quantized target in same unit and provide defined original-to-target rounding evidence. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Verify exact sum of produced shares equals quantized target in same unit and provide defined original-to-target rounding evidence. Validate applicable `Money, CurrencyId, RoundingContext, WeightIdentity, Residual` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Exact amounts, unit IDs and caller-supplied policy
   ↓
Common reconciliation contract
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

**Proposed; NotRun.** **Monetary / NotRun.** USD 10 with weights [1,1,1] at increment 0.01 and declared first-position residual gives 3.34, 3.33, 3.33. Preserve exact total and decline EUR/USD addition. Unknown weight is not zero weight. Verify the reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
