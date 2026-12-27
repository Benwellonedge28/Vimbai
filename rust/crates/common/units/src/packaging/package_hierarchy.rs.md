# packaging/package_hierarchy.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The packages of a product, every edition, and opening packages in packages.

| Rule | Where it is tested |
| --- | --- |
| A new edition does not change the old one | `a_new_edition_does_not_change_the_old_one` |
| Pallets are opened to the last bottle | `packages_in_packages_are_opened_to_the_last` |
| A package cannot hold itself | `a_package_cannot_hold_itself_or_one_that_is_not_there` |
| A bag that varies has to be weighed | `a_bag_that_varies_has_to_be_weighed` |

<!-- Units package hierarchy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **package hierarchy** for `units/packaging`. Planned target `src/packaging/package_hierarchy.rs` appears in the pinned design at source line 694; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A package/count relationship must be editioned and item-specific. Variable content needs batch evidence; package equivalence is not inventory ownership or financial recognition. Validate the entire package hierarchy candidate before promotion. An incomplete candidate cannot publish a canonical entry.

# Integration

~~~text
scoped quantity and reference evidence
   ↓
Units package hierarchy contract
   ↓
domain input review
~~~

# Scalability

No semantic limit is imposed on valid package hierarchy inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified context revision and observation identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: load scoped context only; never reserve stock or post. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ContextMissing`, `IncompatibleContext`, `UncertainMagnitude`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `subjectRef`, `unitId`, `packageRevision`, `sourceQuantity`, `contextRef`, `quality`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Context and packaging (NotRun).** A carton has 12 items at R1 and 10 at R2. A 3-carton historical transaction referencing R1 remains 36 items; a variable carton without batch evidence remains unresolved. Verify the package hierarchy result tracks its own scoped evidence; an unavailable owner result stays unresolved.
