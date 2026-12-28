## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`AuthorityDefinition`: identity, the place it works for, what it does, the days it existed, its names and the laws that give it its powers (`under`). A place a business keeps for itself has no public authority.

| Rule | Where it is tested |
| --- | --- |
| An authority says what it does, and a business's own place has none | `an_authority_says_what_it_does_and_a_business_place_has_none` in `authorities/authority_definition.rs` |
| An authority works for a place of the register on days the place existed | `authorities_work_for_places_of_the_register_on_their_days_and_none_takes_over_from_itself` in `registry/registry_builder.rs` |

<!-- Jurisdiction authority definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **authority definition** for `jurisdiction/authorities`. Planned target `src/authorities/authority_definition.rs` appears in the pinned design at source line 551; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Carry authority definition as a typed element of the authorities boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction authority definition contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid authority definition inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the authority definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
