# definition/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Definition module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named definition module interfaces, including `alias.rs`, `definition_status.rs`, `definition_version.rs`, `effective_period.rs`, `extensions.rs`, `name.rs`, `reference_unit.rs`, `symbol.rs`, `unit.rs`, `unit_kind.rs`. The pinned owner design declares `src/definition/mod.rs` at line 385.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Publish immutable definitions, preserving display aliases, reference units and validity windows; only a new edition changes interpretation. Export the declared local interfaces: `alias.rs`, `definition_status.rs`, `definition_version.rs`, `effective_period.rs`, `extensions.rs`, `name.rs`, `reference_unit.rs`, `symbol.rs`, `unit.rs`, `unit_kind.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `alias.rs`, `definition_status.rs`, `definition_version.rs`, `effective_period.rs`, `extensions.rs`, `name.rs`, `reference_unit.rs`, `symbol.rs`, `unit.rs`, `unit_kind.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Src Definition module boundary
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid definition public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Alias and edition (NotRun). Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. In a synthetic composition fixture, import each previously qualified child (`alias.rs`, `definition_status.rs`, `definition_version.rs`, `effective_period.rs`, `extensions.rs`, `name.rs`, `reference_unit.rs`, `symbol.rs`, `unit.rs`, `unit_kind.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
