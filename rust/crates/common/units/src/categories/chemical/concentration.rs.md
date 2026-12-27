# categories/chemical/concentration.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It has no unit of its own. It is written with others, such as `mg/L`, and read by `parsing/unit_expression.rs`.

# Ownership

This file owns **concentration** for `units/categories/chemical`. Planned target `src/categories/chemical/concentration.rs` appears in the [pinned design](../../../UNITS-DESIGN.md) at source line 558; no existing source is replaced.

Exact planned placement: [pinned master](../../../UNITS-DESIGN.md) at source line 558; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Validate against this category's declared quantity kind and unit, not merely dimensional equality. Explicitly retain any measurement context required by its selected definition. Carry concentration as a typed element of the categories / chemical boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Pure measurement descriptor preserves quantity-kind and declared unit-reference identity independently of display text.

# Integration

```text
exact quantities and dimension definitions
   ↓
concentration
   ↓
measurement and accounting input review
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid concentration inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): A toy unit reference has abstract kind K1 and edition V1 but scope requests K2; return incompatible kind metadata, no real substances or values.

Apply [U2](../../../ACCEPTANCE-148.md#u2) once implemented. Assert concentration behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
