# dimensions/dimension_vector.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Dimensions with whole powers from −128 to 127. A power of zero is not kept, so each combination has one form.

| Rule | Where it is tested |
| --- | --- |
| Dimensions combine and cancel | `dimensions_combine_and_cancel` |
| A power that is too large is refused | `a_power_that_is_too_large_is_refused` |

A broken power, such as the root of a frequency, cannot be written. No unit on record needs one.

<!-- Units dimension vector contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **dimension vector** for `units/dimensions`. Planned target `src/dimensions/dimension_vector.rs` appears in the pinned design at source line 400; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Canonicalize the dimension vector over stable bases; dimension compatibility is necessary but not sufficient for quantity-kind compatibility. Carry dimension vector as a typed element of the dimensions boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units dimension vector contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid dimension vector inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the dimension vector result tracks its own scoped evidence; an unavailable owner result stays unresolved.
