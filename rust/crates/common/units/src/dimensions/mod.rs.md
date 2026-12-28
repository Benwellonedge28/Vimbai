# dimensions/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dimensions module surface and declared child composition, including `compatibility.rs`, `dimension.rs`, `dimension_basis.rs`, `dimension_exponent.rs`, `dimension_vector.rs`, `dimensional_analysis.rs`, `dimensional_equation.rs`, `dimensionless.rs`. The pinned owner design declares `src/dimensions/mod.rs` at line 398.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Canonicalize the dimension vector over stable bases; dimension compatibility is necessary but not sufficient for quantity-kind compatibility. Export the declared local interfaces: `compatibility.rs`, `dimension.rs`, `dimension_basis.rs`, `dimension_exponent.rs`, `dimension_vector.rs`, `dimensional_analysis.rs`, `dimensional_equation.rs`, `dimensionless.rs`, `physical/`, `semantic/`. Imports are inert. Keep the previously verified interfaces `compatibility.rs`, `dimension.rs`, `dimension_basis.rs`, `dimension_exponent.rs`, `dimension_vector.rs`, `dimensional_analysis.rs`, `dimensional_equation.rs`, `dimensionless.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Src Dimensions composition boundary
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid dimensions public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Magnitude and kind (NotRun). Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. Exercise the composition with the verified neighboring interfaces `compatibility.rs`, `dimension.rs`, `dimension_basis.rs`, `dimension_exponent.rs`, `dimension_vector.rs`, `dimensional_analysis.rs`, `dimensional_equation.rs`, `dimensionless.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
