# historical/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No unit on record was ever defined differently in Vimbai. A record keeps the edition of its unit, see `identity/definition_id.rs`, so a second edition will not change it.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `historical_conversion.rs`, `historical_definition.rs`, `historical_lookup.rs`, `historical_unit.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. The pinned owner design declares `src/historical/mod.rs` at line 832.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Resolve with historical edition, location and evidence. Never reinterpret a historical unit by consulting a current alias alone. Export the declared local interfaces: `historical_conversion.rs`, `historical_definition.rs`, `historical_lookup.rs`, `historical_unit.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `historical_conversion.rs`, `historical_definition.rs`, `historical_lookup.rs`, `historical_unit.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Src Historical module boundary
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid historical public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Alias and edition (NotRun). Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. In a synthetic composition fixture, import each previously qualified child (`historical_conversion.rs`, `historical_definition.rs`, `historical_lookup.rs`, `historical_unit.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
