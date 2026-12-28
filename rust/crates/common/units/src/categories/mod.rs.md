# categories/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

# Ownership

This file owns **categories public surface** for `units/categories`. Planned target `src/categories/mod.rs` appears in the [pinned design](../../UNITS-DESIGN.md) at source line 517; no existing source is replaced.

Exact planned placement: [pinned master](../../UNITS-DESIGN.md) at source line 517; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Export each category as a typed family, without treating family membership as conversion authority. Export the declared local interfaces: `acoustic/`, `angular/`, `chemical/`, `commercial/`, `digital/`, `electrical/`, `energy/`, `environmental/`, `financial/`, `labour/`, `mechanical/`, `optical/`, `radiation/`, `temporal/`, `thermal/`, `transport/`. Imports are inert.

Reconciliation rule: Category export identity is a typed family and edition rather than a display label or conversion grant; family membership alone does not permit operations across different kinds. Exact direct child contracts: `acoustic/mod.rs`, `angular/mod.rs`, `chemical/mod.rs`, `commercial/mod.rs`, `digital/mod.rs`, `electrical/mod.rs`, `energy/mod.rs`, `environmental/mod.rs`, `financial/mod.rs`, `labour/mod.rs`, `mechanical/mod.rs`, `optical/mod.rs`, `radiation/mod.rs`, `temporal/mod.rs`, `thermal/mod.rs`, `transport/mod.rs`. Direct child contracts: `acoustic/mod.rs`, `angular/mod.rs`, `chemical/mod.rs`, `commercial/mod.rs`, `digital/mod.rs`, `electrical/mod.rs`, `energy/mod.rs`, `environmental/mod.rs`, `financial/mod.rs`, `labour/mod.rs`, `mechanical/mod.rs`, `optical/mod.rs`, `radiation/mod.rs`, `temporal/mod.rs`, `thermal/mod.rs`, `transport/mod.rs`.

# Integration

```text
exact quantities and dimension definitions
   ↓
categories public surface
   ↓
measurement and accounting input review
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid categories public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Supply two abstract category records labelled same with distinct kind IDs, one representing count and the other an abstract dimensionless ratio; both remain discoverable, cross-kind combination returns KindMismatch, and no category is silently selected.

Apply [U2](../../ACCEPTANCE-148.md#u2) once implemented. Assert categories public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
