# packaging/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Packaging interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `fixed_content.rs`, `gross_quantity.rs`, `mixed_content.rs`, `nested_package.rs`, `net_quantity.rs`, `package_content.rs`, `package_definition.rs`, `package_hierarchy.rs`, `package_quantity.rs`, `package_unit.rs`, `packaging_conversion.rs`, `product_reference.rs`, `tare_quantity.rs`, `validation.rs`, `variable_content.rs`. The pinned owner design declares `src/packaging/mod.rs` at line 690.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A package/count relationship must be editioned and item-specific. Variable content needs batch evidence; package equivalence is not inventory ownership or financial recognition. Export the declared local interfaces: `fixed_content.rs`, `gross_quantity.rs`, `mixed_content.rs`, `nested_package.rs`, `net_quantity.rs`, `package_content.rs`, `package_definition.rs`, `package_hierarchy.rs`, `package_quantity.rs`, `package_unit.rs`, `packaging_conversion.rs`, `product_reference.rs`, `tare_quantity.rs`, `validation.rs`, `variable_content.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `fixed_content.rs`, `gross_quantity.rs`, `mixed_content.rs`, `nested_package.rs`, `net_quantity.rs`, `package_content.rs`, `package_definition.rs`, `package_hierarchy.rs`, `package_quantity.rs`, `package_unit.rs`, `packaging_conversion.rs`, `product_reference.rs`, `tare_quantity.rs`, `validation.rs`, `variable_content.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped quantity and reference evidence
   ↓
Src Packaging interface composition
   ↓
domain input review
~~~

# Scalability

No semantic limit is imposed on valid packaging public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified context revision and observation identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: load scoped context only; never reserve stock or post. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ContextMissing`, `IncompatibleContext`, `UncertainMagnitude`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `subjectRef`, `unitId`, `packageRevision`, `sourceQuantity`, `contextRef`, `quality`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Context and packaging (NotRun). A carton has 12 items at R1 and 10 at R2. A 3-carton historical transaction referencing R1 remains 36 items; a variable carton without batch evidence remains unresolved. For this module, compare closure over `fixed_content.rs`, `gross_quantity.rs`, `mixed_content.rs`, `nested_package.rs`, `net_quantity.rs`, `package_content.rs`, `package_definition.rs`, `package_hierarchy.rs`, `package_quantity.rs`, `package_unit.rs`, `packaging_conversion.rs`, `product_reference.rs`, `tare_quantity.rs`, `validation.rs`, `variable_content.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
