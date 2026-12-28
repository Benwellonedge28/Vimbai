# uncertainty/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. It follows with measured quantities; see `measurement/mod.rs.md`.

<!-- Src Uncertainty interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `confidence_reference.rs`, `coverage_factor.rs`, `expanded_uncertainty.rs`, `measurement_quality.rs`, `propagation_contract.rs`, `relative_uncertainty.rs`, `standard_uncertainty.rs`, `uncertainty.rs`, `uncertainty_interval.rs`. The pinned owner design declares `src/uncertainty/mod.rs` at line 732.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep observation precision, rounding direction, uncertainty basis and provenance separate; an absent uncertainty never means zero, and displayed digits do not prove measurement accuracy. Export the declared local interfaces: `confidence_reference.rs`, `coverage_factor.rs`, `expanded_uncertainty.rs`, `measurement_quality.rs`, `propagation_contract.rs`, `relative_uncertainty.rs`, `standard_uncertainty.rs`, `uncertainty.rs`, `uncertainty_interval.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `confidence_reference.rs`, `coverage_factor.rs`, `expanded_uncertainty.rs`, `measurement_quality.rs`, `propagation_contract.rs`, `relative_uncertainty.rs`, `standard_uncertainty.rs`, `uncertainty.rs`, `uncertainty_interval.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
exact quantities and dimension definitions
   ↓
Src Uncertainty interface composition
   ↓
measurement and accounting input review
~~~

# Scalability

No semantic limit is imposed on valid uncertainty public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Magnitude and kind (NotRun). Exact 1/3 plus 2/3 of one kind is 1; count plus a dimensionless ratio is incompatible. Observed zero, absent quantity and zero denominator have distinct outcomes. For this module, compare closure over `confidence_reference.rs`, `coverage_factor.rs`, `expanded_uncertainty.rs`, `measurement_quality.rs`, `propagation_contract.rs`, `relative_uncertainty.rs`, `standard_uncertainty.rs`, `uncertainty.rs`, `uncertainty_interval.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
