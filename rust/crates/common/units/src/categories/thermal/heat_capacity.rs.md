# categories/thermal/heat_capacity.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It has no unit of its own. It is written with others, such as `J/K`, and read by `parsing/unit_expression.rs`.

<!-- Units heat capacity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **heat capacity** for `units/categories/thermal`. Planned target `src/categories/thermal/heat_capacity.rs` appears in the pinned design at source line 536; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish absolute temperature from an interval before conversion. Only absolute conversions apply affine offsets. Carry heat capacity as a typed element of the categories / thermal boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Units heat capacity contract
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid heat capacity inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Affine conversion (NotRun).** Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. Verify the heat capacity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
