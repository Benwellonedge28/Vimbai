# standards/unece_rec20/mapping.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

About 110 codes of UN/ECE Recommendation 20, both ways. Electronic invoices use them.

| Rule | Where it is tested |
| --- | --- |
| Every code is a unit and is there once | `every_code_is_a_unit_and_is_there_once` |
| A unit has one code to be written with | `a_unit_has_one_code_to_be_written_with` |

The names, sizes and withdrawn codes were compared with an open copy of the list on 2026-12-27. `HAR` and `ARE` are withdrawn: they are read, and `H18` and `H16` are written.

# Ownership

This file owns **mapping** for `units/standards/unece_rec20`. Planned target `src/standards/unece_rec20/mapping.rs` appears in the [pinned design](../../../UNITS-DESIGN.md) at source line 773; no existing source is replaced.


Exact planned placement: [pinned master](../../../UNITS-DESIGN.md) at source line 773; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Resolve external syntax/code only against the named edition and approved mapping. Unsupported or ambiguous codes are not default measurements. Keep mapping candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

Reconciliation rule: Code mapping is edition-qualified and distinct from display aliases.

# Integration

```text
versioned unit registry or legacy inputs
   ↓
mapping
   ↓
unit and alias resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid mapping inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): A code X maps differently in two synthetic editions; lookup pinned old edition retains original mapping.

Apply [U1](../../../ACCEPTANCE-148.md#u1) once implemented. Assert mapping behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
