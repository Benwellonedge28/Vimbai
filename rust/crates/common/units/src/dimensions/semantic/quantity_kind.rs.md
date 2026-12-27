# dimensions/semantic/quantity_kind.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The kinds of quantity, and the words that keep apart what physics alone would mix.

| Rule | Where it is tested |
| --- | --- |
| Every kind can be read and is there once | `every_kind_can_be_read_and_is_there_once` |
| A turning force is not energy, a share is not a cow, and a bag is not a box | `what_physics_alone_would_mix_is_kept_apart` |

<!-- Units quantity kind contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **quantity kind** for `units/dimensions/semantic`. Planned target `src/dimensions/semantic/quantity_kind.rs` appears in the pinned design at source line 418; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Represent semantic kinds independently of the dimension vector; count, ratio and angle cannot be equated merely because exponents are zero. Carry quantity kind as a typed element of the dimensions / semantic boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units quantity kind contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid quantity kind inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the quantity kind result tracks its own scoped evidence; an unavailable owner result stays unresolved.
