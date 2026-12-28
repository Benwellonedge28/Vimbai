# uncertainty/standard_uncertainty.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. It follows with measured quantities; see `measurement/mod.rs.md`.

<!-- Units standard uncertainty contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **standard uncertainty** for `units/uncertainty`. Planned target `src/uncertainty/standard_uncertainty.rs` appears in the pinned design at source line 734; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep observation precision, rounding direction, uncertainty basis and provenance separate; an absent uncertainty never means zero, and displayed digits do not prove measurement accuracy. Carry standard uncertainty as a typed element of the uncertainty boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Units standard uncertainty contract
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid standard uncertainty inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Magnitude and kind (NotRun).** Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Verify the standard uncertainty result tracks its own scoped evidence; an unavailable owner result stays unresolved.
