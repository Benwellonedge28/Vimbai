# quantities/nonnegative_quantity.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `quantities/quantity.rs`. Whoever uses a quantity checks with `is_whole` and `is_negative` whether it makes sense.

<!-- Units nonnegative quantity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **nonnegative quantity** for `units/quantities`. Planned target `src/quantities/nonnegative_quantity.rs` appears in the pinned design at source line 437; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Carry exact magnitude, unit, quantity kind and epistemic state; measured, estimated and derived values retain their evidence separately. Carry nonnegative quantity as a typed element of the quantities boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units nonnegative quantity contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid nonnegative quantity inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the nonnegative quantity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
