# systems/us_customary/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

# Ownership

This file owns **systems / us customary public surface** for `units/systems/us_customary`. Planned target `src/systems/us_customary/mod.rs` appears in the [pinned design](../../../UNITS-DESIGN.md) at source line 485; no existing source is replaced.

Exact planned placement: [pinned master](../../../UNITS-DESIGN.md) at source line 485; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Resolve unit definitions through an explicitly selected measurement system and edition. Equal printed names across systems are not unit equivalence. Export the declared local interfaces: `definitions.rs`, `mapping.rs`. Imports are inert.

Reconciliation rule: US customary system metadata preserves source edition and quantity kind for each mapped reference. Direct child contracts: `definitions.rs`, `mapping.rs`.

# Integration

```text
versioned unit registry or legacy inputs
   ↓
systems / us customary public surface
   ↓
unit and alias resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid systems / us customary public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture has two equal-looking unit abbreviations with distinct quantity kind tags; return each exact mapping and original tag.

Apply [U1](../../../ACCEPTANCE-148.md#u1) once implemented. Assert systems / us customary public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
