# accumulation/sum.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| No values add up to zero, but a missing value makes the total unknown | `nothing_adds_up_to_zero_but_something_missing_does_not` |
| A total is exact and in one unit | `a_total_is_exact_and_in_one_unit` |

<!-- Common sum contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/accumulation/sum.rs` responsibility in the Common design. Return exact zero for an explicitly empty, typed population; withheld or missing inputs remain incomplete rather than producing the same zero. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Return exact zero for an explicitly empty, typed population; withheld or missing inputs remain incomplete rather than producing the same zero. Validate applicable `AccumulatorKey, UnitId, Coverage, SignedAmount, Cursor` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Qualified typed summands with explicit coverage
   ↓
Common sum contract
   ↓
Exact subtotal and coverage result
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `IncompatibleUnit, OverlappingCoverage or IncompleteInput` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `AccumulatorKey, UnitId, Coverage, SignedAmount, Cursor` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Accumulation / NotRun.** USD 12 plus USD -5 plus USD 3 gives USD 10. Resuming does not repeat USD -5; an EUR row is refused instead of folded into USD and overlapping coverage cannot claim a complete sum. Verify the sum result tracks its own scoped evidence; an unavailable owner result stays unresolved.
