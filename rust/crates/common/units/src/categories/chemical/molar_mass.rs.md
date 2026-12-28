# categories/chemical/molar_mass.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It has no unit of its own. It is written with others, such as `g/mol`, and read by `parsing/unit_expression.rs`.

# Ownership

This file owns **molar mass** for `units/categories/chemical`. Planned target `src/categories/chemical/molar_mass.rs` appears in the [pinned design](../../../UNITS-DESIGN.md) at source line 559; no existing source is replaced.

Exact planned placement: [pinned master](../../../UNITS-DESIGN.md) at source line 559; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Validate against this category's declared quantity kind and unit, not merely dimensional equality. Explicitly retain any measurement context required by its selected definition. Carry molar mass as a typed element of the categories / chemical boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Unit-schema validation retains expected quantity-kind and source-edition metadata separately; unknown unit reference is not accepted by label.

# Integration

```text
exact quantities and dimension definitions
   ↓
molar mass
   ↓
measurement and accounting input review
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid molar mass inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by canonical bases and exact operands. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: budget integer magnitudes and intermediate allocations; never approximate because resources ran out. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `KindMismatch`, `InvalidOperand`, `PrecisionUnmet`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `kindId`, `dimensionVector`, `exactMagnitude`, `quality`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture unit-code label U appears under editions E1 and E2, with E1 requested but only E2 observed; return unresolved edition mapping.

Apply [U2](../../../ACCEPTANCE-148.md#u2) once implemented. Assert molar mass behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
