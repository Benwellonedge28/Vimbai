# packaging/package_definition.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One package of one product, with an edition: always the same contents, a number of smaller packages, or different each time.

| Rule | Where it is tested |
| --- | --- |
| A package without contents or edition is refused | `a_package_cannot_hold_itself_or_one_that_is_not_there` in `packaging/package_hierarchy.rs` |

<!-- Units package definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **package definition** for `units/packaging`. Planned target `src/packaging/package_definition.rs` appears in the pinned design at source line 692; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A package/count relationship must be editioned and item-specific. Variable content needs batch evidence; package equivalence is not inventory ownership or financial recognition. Validate the entire package definition candidate before promotion. An incomplete candidate cannot publish a canonical entry.

# Integration

~~~text
scoped quantity and reference evidence
   ↓
Units package definition contract
   ↓
domain input review
~~~

# Scalability

No semantic limit is imposed on valid package definition inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified context revision and observation identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: load scoped context only; never reserve stock or post. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ContextMissing`, `IncompatibleContext`, `UncertainMagnitude`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `subjectRef`, `unitId`, `packageRevision`, `sourceQuantity`, `contextRef`, `quality`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Context and packaging (NotRun).** A carton has 12 items at R1 and 10 at R2. A 3-carton historical transaction referencing R1 remains 36 items; a variable carton without batch evidence remains unresolved. Verify the package definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
