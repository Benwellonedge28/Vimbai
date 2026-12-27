# custom/custom_quantity_kind.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A custom unit that is only counted has a dimension of its own; see `custom/custom_unit.rs`.

<!-- Units custom quantity kind contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **custom quantity kind** for `units/custom`. Planned target `src/custom/custom_quantity_kind.rs` appears in the pinned design at source line 825; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Validate custom units and systems in an approved namespace. A custom definition cannot silently replace a public or historically referenced identity. Carry custom quantity kind as a typed element of the custom boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units custom quantity kind contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid custom quantity kind inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the custom quantity kind result tracks its own scoped evidence; an unavailable owner result stays unresolved.
