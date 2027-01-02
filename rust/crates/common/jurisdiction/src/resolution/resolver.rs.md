## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`applicable`: for each reason asked, every place named for it on the day, with what holds it and what overlaps it. A reason asked and not given is an error. This holds FC-193.

| Rule | Where it is tested |
| --- | --- |
| A business in Rhodesia and then Zimbabwe is shown each on its own days; a reason not given is an error | `a_business_in_rhodesia_and_then_zimbabwe_is_shown_each_on_its_own_days` in `resolution/resolver.rs` |

<!-- Jurisdiction resolver contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **resolver** for `jurisdiction/resolution`. Planned target `src/resolution/resolver.rs` appears in the pinned design at source line 801; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Evaluate only explicitly supplied dimension, date and source context. Preserve the separate positions when multiple eligible candidates remain. Keep resolver candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction resolver contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid resolver inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the resolver result tracks its own scoped evidence; an unavailable owner result stays unresolved.
