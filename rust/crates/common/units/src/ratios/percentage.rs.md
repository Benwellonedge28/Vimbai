# ratios/percentage.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Percent, per mille, basis point, and parts per million and per billion.

| Rule | Where it is tested |
| --- | --- |
| Known sizes are exact | `known_conversions_are_exact` in `conversion/engine.rs` |
| What measures something else is refused | `what_measures_something_else_is_refused` in `conversion/engine.rs` |

<!-- Units percentage contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **percentage** for `units/ratios`. Planned target `src/ratios/percentage.rs` appears in the pinned design at source line 710; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use an exact numerator and nonzero denominator, with declared ratio presentation scale. Do not turn percent, basis-point, ppm or ppb presentation into a different underlying magnitude. Carry percentage as a typed element of the ratios boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units percentage contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid percentage inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the percentage result tracks its own scoped evidence; an unavailable owner result stays unresolved.
