## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`holders` walks from a place to everything that holds it on a day, leaving out what excludes it. `check_graph` refuses a place that would hold itself, succeed itself or delegate to itself, on any day and as known on any day; places that overlap may point at each other. No recursion is used, and every step is charged to the caller's budget.

| Rule | Where it is tested |
| --- | --- |
| A district is held by its province, its country and the union the country joined | `a_district_is_held_by_its_province_its_country_and_the_union_the_country_joined` in `relationships/relationship_graph.rs` |
| A place left out is not held by what leaves it out | `a_place_left_out_is_not_held_by_what_leaves_it_out` in `relationships/relationship_graph.rs` |
| Places may overlap each other but may not hold each other | `places_may_overlap_each_other_but_may_not_hold_each_other` in `relationships/relationship_graph.rs` |
| A cycle that appears only later is found | `a_cycle_that_appears_only_later_is_found` in `relationships/relationship_graph.rs` |
| A place cannot take over from itself through others | `a_place_cannot_take_over_from_itself_through_others` in `relationships/relationship_graph.rs` |
| A small budget stops the walk | `a_small_budget_stops_the_walk` in `relationships/relationship_graph.rs` |

<!-- Jurisdiction relationship graph contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **relationship graph** for `jurisdiction/relationships`. Planned target `src/relationships/relationship_graph.rs` appears in the pinned design at source line 755; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Evaluate only explicitly supplied dimension, date and source context. Preserve the separate positions when multiple eligible candidates remain. Carry relationship graph as a typed element of the relationships boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction relationship graph contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid relationship graph inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the relationship graph result tracks its own scoped evidence; an unavailable owner result stays unresolved.
