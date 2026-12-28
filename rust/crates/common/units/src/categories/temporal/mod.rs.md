# categories/temporal/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Its units are in the tables of `systems`.

<!-- Src Categories Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src categories temporal module surface and declared child composition, including `calendar_unit_reference.rs`, `duration.rs`, `frequency.rs`. The pinned owner design declares `src/categories/temporal/mod.rs` at line 578.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Distinguish exact elapsed duration from civil periods that require a Calendar reference and explicit anchor. Export the declared local interfaces: `calendar_unit_reference.rs`, `duration.rs`, `frequency.rs`. Imports are inert. Keep the previously verified interfaces `calendar_unit_reference.rs`, `duration.rs`, `frequency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Src Categories Temporal composition boundary
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid categories / temporal public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Affine conversion (NotRun). Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. Exercise the composition with the verified neighboring interfaces `calendar_unit_reference.rs`, `duration.rs`, `frequency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
