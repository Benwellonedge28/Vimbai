# systems/si/accepted_non_si.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Units used beside the international system: litre, tonne, hour, hectare and others. A month is not a number of days, and an hour is not a part of a month.

| Rule | Where it is tested |
| --- | --- |
| Known sizes are exact | `known_conversions_are_exact` in `conversion/engine.rs` |
| What measures something else is refused | `what_measures_something_else_is_refused` in `conversion/engine.rs` |

The sizes were written from general knowledge of the source each table names, and compared with an open copy of UN/ECE Recommendation 20 on 2026-12-27.

<!-- Units accepted non si contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **accepted non si** for `units/systems/si`. Planned target `src/systems/si/accepted_non_si.rs` appears in the pinned design at source line 473; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve unit definitions through an explicitly selected measurement system and edition. Equal printed names across systems are not unit equivalence. Carry accepted non si as a typed element of the systems / si boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units accepted non si contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid accepted non si inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the accepted non si result tracks its own scoped evidence; an unavailable owner result stays unresolved.
