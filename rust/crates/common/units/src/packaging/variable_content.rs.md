# packaging/variable_content.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `Contents` in `packaging/package_definition.rs`.

<!-- Units variable content contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **variable content** for `units/packaging`. Planned target `src/packaging/variable_content.rs` appears in the pinned design at source line 697; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A package/count relationship must be editioned and item-specific. Variable content needs batch evidence; package equivalence is not inventory ownership or financial recognition. Carry variable content as a typed element of the packaging boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
scoped quantity and reference evidence
   ↓
Units variable content contract
   ↓
domain input review
~~~

# Scalability

No semantic limit is imposed on valid variable content inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified context revision and observation identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: load scoped context only; never reserve stock or post. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ContextMissing`, `IncompatibleContext`, `UncertainMagnitude`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `subjectRef`, `unitId`, `packageRevision`, `sourceQuantity`, `contextRef`, `quality`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Context and packaging (NotRun).** A carton has 12 items at R1 and 10 at R2. A 3-carton historical transaction referencing R1 remains 36 items; a variable carton without batch evidence remains unresolved. Verify the variable content result tracks its own scoped evidence; an unavailable owner result stays unresolved.
