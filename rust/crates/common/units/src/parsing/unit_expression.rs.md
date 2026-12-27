# parsing/unit_expression.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reads units as people write them. At most 200 letters and 16 parts. Brackets are refused.

| Rule | Where it is tested |
| --- | --- |
| Signs, names, powers and compounds | `units_are_read_as_people_write_them` |
| What makes no sense is refused | `what_makes_no_sense_is_refused` |

A stroke divides by the one part after it: `kg/m*s` is kilograms per metre, times seconds.

<!-- Units unit expression contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **unit expression** for `units/parsing`. Planned target `src/parsing/unit_expression.rs` appears in the pinned design at source line 860; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Expose visible names/candidates without rebinding stored unit identity. Preserve original input with explicit unresolved or ambiguous status. Carry unit expression as a typed element of the parsing boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units unit expression contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid unit expression inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the unit expression result tracks its own scoped evidence; an unavailable owner result stays unresolved.
