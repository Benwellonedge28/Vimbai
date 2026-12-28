# custom/registration.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `custom/custom_unit.rs`.

<!-- Units registration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **registration** for `units/custom`. Planned target `src/custom/registration.rs` appears in the pinned design at source line 828; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Validate custom units and systems in an approved namespace. A custom definition cannot silently replace a public or historically referenced identity. Validate the entire registration candidate before promotion. An incomplete candidate cannot publish a canonical entry.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units registration contract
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

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the registration result tracks its own scoped evidence; an unavailable owner result stays unresolved.
