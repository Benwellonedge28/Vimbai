# categories/temporal/frequency.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is a kind in `dimensions/semantic/quantity_kind.rs`, and its units are in the tables of `systems`.

<!-- Units frequency contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **frequency** for `units/categories/temporal`. Planned target `src/categories/temporal/frequency.rs` appears in the pinned design at source line 580; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact elapsed duration from civil periods that require a Calendar reference and explicit anchor. Carry frequency as a typed element of the categories / temporal boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Units frequency contract
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid frequency inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Affine conversion (NotRun).** Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. Verify the frequency result tracks its own scoped evidence; an unavailable owner result stays unresolved.
