# custom/custom_unit.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A unit of one organisation or region, in its own namespace and with a source.

| Rule | Where it is tested |
| --- | --- |
| Two markets may each have a basket, and neither is guessed | `two_markets_may_have_their_own_basket_and_neither_is_guessed` |
| What is only counted becomes nothing else | `what_is_only_counted_becomes_nothing_else` |
| Nobody can give `kg` another meaning | `known_units_cannot_be_given_another_meaning` |

<!-- Units custom unit contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **custom unit** for `units/custom`. Planned target `src/custom/custom_unit.rs` appears in the pinned design at source line 823; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Validate custom units and systems in an approved namespace. A custom definition cannot silently replace a public or historically referenced identity. Carry custom unit as a typed element of the custom boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units custom unit contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid custom unit inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the custom unit result tracks its own scoped evidence; an unavailable owner result stays unresolved.
