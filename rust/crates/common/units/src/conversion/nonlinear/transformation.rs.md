# conversion/nonlinear/transformation.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No decibels, pH or other scales that are not straight are on record, because nothing in Vimbai uses them.

<!-- Units transformation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **transformation** for `units/conversion/nonlinear`. Planned target `src/conversion/nonlinear/transformation.rs` appears in the pinned design at source line 657; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Validate applicability and domain before invoking a registered transform; an inverse is available only when declared for that domain. Keep transformation separate from canonical identity, retaining profile edition, input origin and ambiguity.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Units transformation contract
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid transformation inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Affine conversion (NotRun).** Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. Verify the transformation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
