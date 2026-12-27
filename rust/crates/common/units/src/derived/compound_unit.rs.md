# derived/compound_unit.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Unit`: one unit, or several with their powers. It is what every quantity carries, and `reference` is how a record keeps it.

| Rule | Where it is tested |
| --- | --- |
| The order of the parts does not matter | `the_order_of_the_parts_does_not_matter` in `parsing/unit_expression.rs` |
| A reference is read back with its edition | `a_reference_is_read_back_and_keeps_the_edition` in `parsing/unit_expression.rs` |

<!-- Units compound unit contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **compound unit** for `units/derived`. Planned target `src/derived/compound_unit.rs` appears in the pinned design at source line 626; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Derive canonical unit expressions by exact exponent operations with ordered factors; retain semantic reasons for any unsupported composition. Carry compound unit as a typed element of the derived boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units compound unit contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid compound unit inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the compound unit result tracks its own scoped evidence; an unavailable owner result stays unresolved.
