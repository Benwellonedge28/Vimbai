# geography/regional_usage.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A unit that has one size here and another there is two units, each with its own namespace; see `registry/lookup.rs`.

<!-- Regional usage in units; planned design only, no implementation claimed. -->

# Ownership

This file owns the regional usage rule and qualification boundary within geography. The pinned owner design declares `src/geography/regional_usage.rs` at line 844.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Resolve with historical edition, location and evidence. Never reinterpret a historical unit by consulting a current alias alone. Carry regional usage as a typed element of the geography boundary; distinguish absent data, explicit values and failed qualification. Usage of unit U in region A is a recorded observation; absent region-B usage does not prohibit U there or rewrite its definition.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Regional usage in units
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid regional usage inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Usage of unit U in region A is a recorded observation; absent region-B usage does not prohibit U there or rewrite its definition.
