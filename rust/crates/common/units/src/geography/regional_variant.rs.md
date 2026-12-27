# geography/regional_variant.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A unit that has one size here and another there is two units, each with its own namespace; see `registry/lookup.rs`.

<!-- Regional variant in units; planned design only, no implementation claimed. -->

# Ownership

This file owns the regional variant rule and qualification boundary within geography. The pinned owner design declares `src/geography/regional_variant.rs` at line 845.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Resolve with historical edition, location and evidence. Never reinterpret a historical unit by consulting a current alias alone. Carry regional variant as a typed element of the geography boundary; distinguish absent data, explicit values and failed qualification. For same label shared by two regional unit variants, retain exact conversion metadata for each definition. An edition-A lookup cannot consume edition-B conversion.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Regional variant in units
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid regional variant inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** For same label shared by two regional unit variants, retain exact conversion metadata for each definition. An edition-A lookup cannot consume edition-B conversion.
