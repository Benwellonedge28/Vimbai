# accumulation/signed_movement.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Opening balance and movements give the closing balance, and the difference from a stated one keeps its sign | `opening_and_movements_give_the_closing_balance` |
| A size with a minus and another unit are refused | `a_minus_in_front_of_a_size_and_another_unit_are_refused` |

<!-- Common signed movement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/accumulation/signed_movement.rs` responsibility in the Common design. Compute opening plus individually signed approved movements to closing; keep source sign convention explicit and reconcile by unit, not absolute magnitude. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Compute opening plus individually signed approved movements to closing; keep source sign convention explicit and reconcile by unit, not absolute magnitude. Validate applicable `AccumulatorKey, UnitId, Coverage, SignedAmount, Cursor` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Qualified typed summands with explicit coverage
   ↓
Common signed movement contract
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

**Proposed; NotRun.** **Accumulation / NotRun.** USD 12 plus USD -5 plus USD 3 gives USD 10. Resuming does not repeat USD -5; an EUR row is refused instead of folded into USD and overlapping coverage cannot claim a complete sum. Verify the signed movement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
