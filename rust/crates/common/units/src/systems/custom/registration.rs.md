# systems/custom/registration.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The namespace of a custom unit is its system; see `custom/custom_unit.rs`.

<!-- Registration in units; planned design only, no implementation claimed. -->

# Ownership

This file owns the registration rule and qualification boundary within systems. The pinned owner design declares `src/systems/custom/registration.rs` at line 505.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Validate custom units and systems in an approved namespace. A custom definition cannot silently replace a public or historically referenced identity. Validate the entire registration candidate before promotion. An incomplete candidate cannot publish a canonical entry. Two reviewed custom units share short label Q but use distinct namespaces; registering one must not override the other or create a default conversion between dimensions.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Registration in units
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid registration inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Two reviewed custom units share short label Q but use distinct namespaces; registering one must not override the other or create a default conversion between dimensions.
