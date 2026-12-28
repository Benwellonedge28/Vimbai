# parsing/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

# Ownership

This file owns **parsing public surface** for `units/parsing`. Planned target `src/parsing/mod.rs` appears in the [pinned design](../../UNITS-DESIGN.md) at source line 858; no existing source is replaced.

Exact planned placement: [pinned master](../../UNITS-DESIGN.md) at source line 858; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Expose visible names/candidates without rebinding stored unit identity. Preserve original input with explicit unresolved or ambiguous status. Export the declared local interfaces: `ambiguity.rs`, `exponent.rs`, `parser_limits.rs`, `prefix_resolution.rs`, `quantity_expression.rs`, `symbol_resolution.rs`, `tokenizer.rs`, `unit_expression.rs`. Imports are inert.

Reconciliation rule: Parsing composition keeps typed unit candidates and original input separate when label resolution is ambiguous. Direct child contracts: `ambiguity.rs`, `exponent.rs`, `parser_limits.rs`, `prefix_resolution.rs`, `quantity_expression.rs`, `symbol_resolution.rs`, `tokenizer.rs`, `unit_expression.rs`.

# Integration

```text
versioned unit registry or legacy inputs
   ↓
parsing public surface
   ↓
unit and alias resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid parsing public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Synthetic input label U names two candidate unit IDs in separate schemes; return both candidates and unresolved mapping.

Apply [U1](../../ACCEPTANCE-148.md#u1) once implemented. Assert parsing public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
