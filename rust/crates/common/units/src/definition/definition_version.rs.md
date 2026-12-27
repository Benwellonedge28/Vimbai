# definition/definition_version.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `identity/definition_id.rs`.

<!-- Units definition version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **definition version** for `units/definition`. Planned target `src/definition/definition_version.rs` appears in the pinned design at source line 392; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publish immutable definitions, preserving display aliases, reference units and validity windows; only a new edition changes interpretation. Pin definition version before lookup and replay; a missing version cannot silently resolve to the newest edition.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units definition version contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid definition version inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the definition version result tracks its own scoped evidence; an unavailable owner result stays unresolved.
