# precision/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Rounding is in `rust/crates/common/src/numeric/rounding`, and is used here only when a figure is written; see `formatting/quantity_format.rs`.

<!-- Src Precision module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named precision module interfaces, including `decimal_places.rs`, `error_bounds.rs`, `precision_policy.rs`, `precision_validation.rs`, `quantization.rs`, `resolution.rs`, `rounding_mode.rs`, `rounding_reference.rs`, `significant_figures.rs`, `tolerance.rs`. The pinned owner design declares `src/precision/mod.rs` at line 719.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep observation precision, rounding direction, uncertainty basis and provenance separate; an absent uncertainty never means zero, and displayed digits do not prove measurement accuracy. Export the declared local interfaces: `decimal_places.rs`, `error_bounds.rs`, `precision_policy.rs`, `precision_validation.rs`, `quantization.rs`, `resolution.rs`, `rounding_mode.rs`, `rounding_reference.rs`, `significant_figures.rs`, `tolerance.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `decimal_places.rs`, `error_bounds.rs`, `precision_policy.rs`, `precision_validation.rs`, `quantization.rs`, `resolution.rs`, `rounding_mode.rs`, `rounding_reference.rs`, `significant_figures.rs`, `tolerance.rs`. Importing the group dispatches no work.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Src Precision module boundary
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid precision public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Magnitude and kind (NotRun). Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. In a synthetic composition fixture, import each previously qualified child (`decimal_places.rs`, `error_bounds.rs`, `precision_policy.rs`, `precision_validation.rs`, `quantization.rs`, `resolution.rs`, `rounding_mode.rs`, `rounding_reference.rs`, `significant_figures.rs`, `tolerance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
