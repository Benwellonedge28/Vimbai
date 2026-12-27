# quantities/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Quantities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `continuous_quantity.rs`, `discrete_quantity.rs`, `estimated_quantity.rs`, `exact_quantity.rs`, `measured_quantity.rs`, `nonnegative_quantity.rs`, `quantity.rs`, `quantity_collection.rs`, `quantity_interval.rs`, `quantity_kind.rs`, `quantity_range.rs`, `quantity_reference.rs`, `quantity_value.rs`, `signed_quantity.rs`. The pinned owner design declares `src/quantities/mod.rs` at line 426.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Carry exact magnitude, unit, quantity kind and epistemic state; measured, estimated and derived values retain their evidence separately. Export the declared local interfaces: `arithmetic/`, `continuous_quantity.rs`, `discrete_quantity.rs`, `estimated_quantity.rs`, `exact_quantity.rs`, `measured_quantity.rs`, `nonnegative_quantity.rs`, `quantity.rs`, `quantity_collection.rs`, `quantity_interval.rs`, `quantity_kind.rs`, `quantity_range.rs`, `quantity_reference.rs`, `quantity_value.rs`, `signed_quantity.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `continuous_quantity.rs`, `discrete_quantity.rs`, `estimated_quantity.rs`, `exact_quantity.rs`, `measured_quantity.rs`, `nonnegative_quantity.rs`, `quantity.rs`, `quantity_collection.rs`, `quantity_interval.rs`, `quantity_kind.rs`, `quantity_range.rs`, `quantity_reference.rs`, `quantity_value.rs`, `signed_quantity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Src Quantities interface composition
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid quantities public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Magnitude and kind (NotRun). Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. For this module, compare closure over `continuous_quantity.rs`, `discrete_quantity.rs`, `estimated_quantity.rs`, `exact_quantity.rs`, `measured_quantity.rs`, `nonnegative_quantity.rs`, `quantity.rs`, `quantity_collection.rs`, `quantity_interval.rs`, `quantity_kind.rs`, `quantity_range.rs`, `quantity_reference.rs`, `quantity_value.rs`, `signed_quantity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
